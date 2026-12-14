// O mdBook não traduz as frases da busca, que são montadas por um script dele.
// Este script observa o cabeçalho dos resultados e troca cada frase pela versão em português.
(function () {
    const header = document.getElementById("mdbook-searchresults-header");
    if (!header) {
        return;
    }
    const translate = () => {
        const text = header.textContent;
        let match = text.match(/^No search results for '(.*)'\.$/);
        if (match) {
            header.textContent = `Nenhum resultado para “${match[1]}”.`;
            return;
        }
        match = text.match(/^(\d+) search results? for '(.*)':$/);
        if (match) {
            const plural = match[1] === "1" ? "" : "s";
            header.textContent = `${match[1]} resultado${plural} para “${match[2]}”:`;
        }
    };
    // Depois da troca, o texto já não bate com as frases em inglês, e o observador para.
    new MutationObserver(translate).observe(header, { childList: true, subtree: true });
})();
