(function () {
  function escapeHtml(str) {
    return str
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
  }

  const TOKEN_REGEX = new RegExp(
    [
      "(\\{-#.*?-\\})",                                                      // 1: pragma
      "(--.*$)",                                                             // 2: line comment
      "(\\{!.*?!\\})",                                                       // 3: interaction hole
      "\\b(module|where|open|import|data|record|postulate|abstract|private|mutual|let|in|with|rewrite|constructor|field|variable)\\b", // 4: keyword
      "\\b(Type|Set|Prop|I|i0|i1|hcomp|hfill|transp|transport|Path|PathP)\\b", // 5: primitive / cubical builtin
      "([→←⇒⇔↦λ≡∼≃≅≠∙□⊔∧∨¬∀∃ΣΠ×⊎⊤⊥♭♯◯∂∇∫∮∘⊗⊕†ℏℓ∈⊆⊢])"                        // 6: HoTT/physics Unicode operator
    ].join("|"),
    "gm"
  );

  function highlightAgda(source) {
    return source
      .split("\n")
      .map((line) => {
        // Highlight top-level declaration name before ` : `
        let declPrefix = "";
        let rest = line;
        const declMatch = line.match(/^([^\s:(){}[\]"]+?)(\s+:\s+)(.*)$/);
        if (declMatch && !/^(open|import|module|data|record|variable)\b/.test(declMatch[1])) {
          declPrefix =
            `<span class="agda-fn">${escapeHtml(declMatch[1])}</span>` +
            `<span class="agda-sym">${escapeHtml(declMatch[2])}</span>`;
          rest = declMatch[3];
        }

        let out = "";
        let lastIdx = 0;
        TOKEN_REGEX.lastIndex = 0;
        let m;

        while ((m = TOKEN_REGEX.exec(rest)) !== null) {
          if (m.index > lastIdx) {
            out += escapeHtml(rest.slice(lastIdx, m.index));
          }
          const full = escapeHtml(m[0]);
          if (m[1]) {
            out += `<span class="agda-pragma">${full}</span>`;
          } else if (m[2]) {
            out += `<span class="agda-comment">${full}</span>`;
          } else if (m[3]) {
            out += `<span class="agda-hole">${full}</span>`;
          } else if (m[4]) {
            out += `<span class="agda-kw">${full}</span>`;
          } else if (m[5]) {
            out += `<span class="agda-prim">${full}</span>`;
          } else if (m[6]) {
            out += `<span class="agda-sym">${full}</span>`;
          }
          lastIdx = TOKEN_REGEX.lastIndex;
        }

        if (lastIdx < rest.length) {
          out += escapeHtml(rest.slice(lastIdx));
        }
        return declPrefix + out;
      })
      .join("\n");
  }

  function attachCopyButton(pre, rawText) {
    pre.classList.add("code-block-wrap");
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "copy-code-btn";
    btn.textContent = "Copy";
    btn.setAttribute("aria-label", "Copy code to clipboard");

    btn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(rawText);
        btn.textContent = "Copied ✓";
        btn.classList.add("copied");
      } catch {
        btn.textContent = "Failed";
      }
      setTimeout(() => {
        btn.textContent = "Copy";
        btn.classList.remove("copied");
      }, 1600);
    });

    pre.appendChild(btn);
  }

  document.addEventListener("DOMContentLoaded", () => {
    document.querySelectorAll("pre").forEach((pre) => {
      const code = pre.querySelector("code");
      const rawText = (code ? code.textContent : pre.textContent) || "";
      if (code && (code.classList.contains("language-agda") || code.classList.contains("agda"))) {
        code.innerHTML = highlightAgda(rawText);
      }
      attachCopyButton(pre, rawText);
    });
  });
})();
