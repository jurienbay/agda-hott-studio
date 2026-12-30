mod agda;
mod app;
mod buffer;
mod collab;
mod config;
mod cubical;
mod goals;
mod gui;
mod highlight;
mod history;
mod input;
mod narrator;
mod outline;
mod picker;
mod search;
mod sketchpad;
mod span;
mod switcher;
mod theme;
mod ui;
mod unicode;

use agda::{AgdaClient, AgdaEvent};
use anyhow::Result;
use app::{AgdaFollowUp, App};
use collab::CollabSession;
use crossterm::{
    event::{
        DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        Event, EventStream,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use futures::StreamExt;
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{env, io, path::PathBuf};
use tokio::sync::mpsc;

enum FrontendMode {
    Tui,
    Gui,
}

pub enum CollabMode {
    None,
    Host(String),
    Join(String),
    Room {
        relay_url: Option<String>,
        room: String,
    },
}

fn parse_args() -> (FrontendMode, CollabMode, PathBuf) {
    let mut mode = FrontendMode::Tui;
    let mut collab_mode = CollabMode::None;
    let mut room_arg: Option<String> = None;
    let mut relay_arg: Option<String> = env::var("AGDA_HOTT_RELAY").ok();
    let mut file_arg = None;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--gui" | "-g" => mode = FrontendMode::Gui,
            "--tui" | "-t" => mode = FrontendMode::Tui,
            "--host" => {
                let addr = args.next().unwrap_or_else(|| "0.0.0.0:9420".to_string());
                collab_mode = CollabMode::Host(addr);
            }
            "--join" => {
                let url = args
                    .next()
                    .unwrap_or_else(|| "ws://127.0.0.1:9420".to_string());
                collab_mode = CollabMode::Join(url);
            }
            "--room" => {
                room_arg = Some(args.next().unwrap_or_else(|| "default".to_string()));
            }
            "--relay" => {
                if let Some(url) = args.next() {
                    relay_arg = Some(url);
                }
            }
            "--help" | "-h" => {
                println!(
                    "Usage: agda-hott-studio [--tui | --gui] [--host ADDR | --join WS_URL | --room NAME [--relay WS_URL]] [FILE.agda]"
                );
                std::process::exit(0);
            }
            other => file_arg = Some(other.to_string()),
        }
    }

    if let Some(room) = room_arg {
        collab_mode = CollabMode::Room {
            relay_url: relay_arg,
            room,
        };
    }

    let path = PathBuf::from(file_arg.unwrap_or_else(|| "Sandbox.agda".to_string()));
    (mode, collab_mode, path)
}

fn main() -> Result<()> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let (mode, collab_mode, file_path) = parse_args();
    match mode {
        FrontendMode::Gui => gui::run_gui(file_path, collab_mode),
        FrontendMode::Tui => run_tui(file_path, collab_mode),
    }
}

#[tokio::main]
async fn run_tui(file_path: PathBuf, collab_mode: CollabMode) -> Result<()> {
    let mut app = App::new(file_path.clone())?;
    let initial_text = app.buffers.active().rope.to_string();
    app.collab = match collab_mode {
        CollabMode::None => None,
        CollabMode::Host(addr) => Some(CollabSession::host(&addr, &initial_text).await?),
        CollabMode::Join(url) => Some(CollabSession::join(&url, &initial_text).await?),
        CollabMode::Room { relay_url, room } => {
            let effective_relay = relay_url.unwrap_or_else(|| app.keys.relay_url.clone());
            Some(CollabSession::join_room(&effective_relay, &room, &initial_text).await?)
        }
    };
    if let Some(ref session) = app.collab {
        app.status_msg = format!("🌐 {} | {}", session.endpoint_label, app.status_msg);
    }

    let (tx, mut rx) = mpsc::unbounded_channel::<AgdaEvent>();
    let mut agda = AgdaClient::spawn(&file_path, tx).await?;
    agda.load().await?;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(
        stdout,
        EnterAlternateScreen,
        EnableMouseCapture,
        EnableBracketedPaste
    )?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;
    let mut events = EventStream::new();

    loop {
        terminal.draw(|f| ui::draw_ui(f, &mut app))?;

        let (text_changed, follow_cursor) = app.poll_collab();
        if let Some(target_char) = follow_cursor {
            let buf = app.buffers.active_mut();
            buf.cursor_char = target_char.min(buf.rope.len_chars());
            buf.sync_preferred_col();
        }
        if text_changed {
            app.buffers.active_mut().save()?;
            agda.load().await?;
        }

        tokio::select! {
            Some(Ok(ev)) = events.next() => {
                let before_text = if app.collab.is_some() {
                    Some(app.buffers.active().rope.to_string())
                } else {
                    None
                };

                match ev {
                    Event::Key(key) => {
                        if input::handle_key_event(key, &mut app, &mut agda).await? {
                            break;
                        }
                    }
                    Event::Paste(pasted) => {
                        let normalized = pasted.replace("\r\n", "\n");
                        let count = normalized.chars().count();
                        if let Some(ref mut prompt) = app.prompt {
                            prompt.input.push_str(&normalized);
                        } else if let Some(ref mut search) = app.search_about {
                            search.query.push_str(&normalized);
                        } else {
                            app.buffers.active_mut().insert_text(&normalized);
                            app.status_msg = format!("Pasted {} chars ✓", count);
                        }
                    }
                    Event::Mouse(mouse) => {
                        let size = terminal.size()?;
                        input::handle_mouse_event(mouse, size.width, size.height, &mut app, &mut agda).await?;
                    }
                    _ => {}
                }

                if let (Some(prev), Some(session)) = (before_text, app.collab.as_ref()) {
                    let after = app.buffers.active().rope.to_string();
                    if after != prev {
                        session.broadcast_local_text(&after);
                    }
                    session.broadcast_cursor(
                        app.buffers.active().cursor_char,
                        app.buffers.active().goals.active_goal_id,
                    );
                }
            }
            Some(ev) = rx.recv() => {
                if let Some(follow_up) = app.handle_agda_event(ev) {
                    match follow_up {
                        AgdaFollowUp::InspectGoal(id) => {
                            agda.goal_type_and_context(id).await?;
                        }
                        AgdaFollowUp::SaveAndReload => {
                            app.buffers.active_mut().save()?;
                            if let Some(ref session) = app.collab {
                                session.broadcast_local_text(&app.buffers.active().rope.to_string());
                            }
                            agda.load().await?;
                        }
                    }
                }
            }
            _ = tokio::time::sleep(std::time::Duration::from_millis(30)), if app.collab.is_some() => {}
        }
    }

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture,
        DisableBracketedPaste
    )?;
    Ok(())
}
