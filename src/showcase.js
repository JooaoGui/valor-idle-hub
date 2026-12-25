((data) => {
    // Só aparência: um cartão ao lado do relatório que o próprio jogo mostra no modo economia.
    // O botão flutuante do Otimizador cobre o menu do jogo; o hub já tem o seu, e Alt+O continua valendo.
    if (!document.getElementById("valor-hub-ajustes")) {
        const style = document.createElement("style");
        style.id = "valor-hub-ajustes";
        style.textContent = "#vo-otimizador-btn { display: none !important; }";
        document.head.append(style);
    }
    let card = document.getElementById("valor-hub-economia");
    const report = document.getElementById("ecoBox");
    if (!data || !report) {
        card?.remove();
        return false;
    }
    const element = (tag, name, text) => {
        const node = document.createElement(tag);
        node.className = name;
        if (text) node.textContent = text;
        return node;
    };
    if (!card) {
        card = element("div", "");
        card.id = "valor-hub-economia";
        const style = element("style", "", `
            #valor-hub-economia { display: none; }
            body.eco #valor-hub-economia { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 20px;
                position: relative; z-index: 5; line-height: 1.3; background: #08070f;
                /* Espaço para os baús e botões que o jogo deixa flutuando sobre a área. */
                padding: 8px 20px 50px 68px; }
            body.eco #laneWrap:has(#valor-hub-economia) #ecoBox { min-height: 0; padding-bottom: 6px; }
            body.eco #laneWrap:has(#valor-hub-economia) .eco-l { display: none; }
            body.eco.lane-fs #laneWrap:has(#valor-hub-economia) { flex-direction: column; }
            /* "lighten" some com o fundo preto dos GIFs. */
            #valor-hub-economia img { height: 132px; max-width: min(220px, 100%); object-fit: contain;
                image-rendering: pixelated; mix-blend-mode: lighten; }
            #valor-hub-economia .vh-n { flex: 1 1 260px; min-width: 0; max-width: 1200px; display: grid; gap: 6px;
                grid-template-columns: repeat(3, minmax(0, 1fr)); }
            #valor-hub-economia .vh-c { min-width: 0; padding: 6px 10px; background: rgba(255, 255, 255, 0.05); }
            #valor-hub-economia small { display: block; font-size: 11px; color: #b4afc9; }
            #valor-hub-economia b { display: block; font-size: 17px; color: #fff;
                white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
            #valor-hub-economia .vh-a { grid-column: 1 / -1; font-size: 13px; color: #ffc861; }
            @media (min-width: 1161px) {
                body.eco #laneWrap:has(#valor-hub-economia) { min-height: 310px; background: #08070f; }
                body.eco #laneWrap:has(.tr-c[data-tc="2"]) #valor-hub-economia { padding-left: 140px; }
            }
            @media (min-width: 1500px) {
                #valor-hub-economia .vh-n { grid-template-columns: repeat(9, minmax(0, 1fr)); }
            }
            @media (max-width: 760px) {
                /* Cabeçalho de altura fixa: as contas ficam na mesma linha lado a lado. */
                body.eco #laneWrap:has(#valor-hub-economia) .eco-top { display: grid; gap: 2px;
                    grid-template-columns: minmax(0, 1fr); grid-template-rows: repeat(3, 20px); }
                body.eco #laneWrap:has(#valor-hub-economia) .eco-top > * { min-width: 0; white-space: nowrap;
                    overflow: hidden; text-overflow: ellipsis; }
                body.eco #laneWrap:has(#valor-hub-economia) #ecoBox { min-height: 162px; }
                body.eco #valor-hub-economia { padding: 8px 8px 50px; justify-content: center; }
                #valor-hub-economia img { height: 96px; }
                #valor-hub-economia .vh-n { flex-basis: 100%; }
                #valor-hub-economia .vh-c { padding: 5px 8px; }
                #valor-hub-economia b { font-size: 15px; }
            }
            @media (max-width: 420px) {
                #valor-hub-economia .vh-c { padding: 5px 6px; }
                #valor-hub-economia b { font-size: 13px; }
            }
        `);
        const art = element("img", "");
        art.alt = "";
        // Pixel art cresce sem borrar; imagem maior que o espaço encolhe com suavização.
        art.onload = () => { art.style.imageRendering = art.naturalHeight > 132 ? "auto" : "pixelated"; };
        card.append(style, art, element("div", "vh-n"));
    }
    if (report.nextElementSibling !== card) report.after(card);
    const content = JSON.stringify(data.cards) + data.alert;
    if (card.dataset.content !== content) {
        card.dataset.content = content;
        const cells = data.cards.map(([label, value]) => {
            const cell = element("div", "vh-c");
            cell.append(element("small", "", label), element("b", "", value));
            return cell;
        });
        if (data.alert) cells.push(element("div", "vh-a", `⚠ ${data.alert}`));
        card.querySelector(".vh-n").replaceChildren(...cells);
    }
    // Pede a imagem só quando ela mudou; ela é grande demais para ir em toda atualização.
    // Marca o pedido já aqui, para uma página lenta não receber a mesma imagem várias vezes.
    if (card.dataset.art === String(data.art)) return false;
    card.dataset.art = data.art;
    return true;
})
