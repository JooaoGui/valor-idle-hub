(() => {
    const visible = (element) => element?.checkVisibility({ visibilityProperty: true, opacityProperty: true });
    if (location.origin !== "https://valoridle.com.br" || !visible(document.querySelector("#acctChip"))) {
        return null;
    }
    const panel = document.querySelector("#panel > .sec.bx2");
    if (!visible(panel)) return null;

    const count = (element) => {
        if (!visible(element)) return null;
        // O jogo abrevia milhares (por exemplo x1,2K); não são contagens exatas.
        const match = /^x\s*(\d+)$/.exec(element.innerText.trim());
        if (!match) return null;
        const value = Number(match[1]);
        return Number.isSafeInteger(value) && value <= 4294967295 ? value : null;
    };

    const grid = panel.querySelector(".chest-grid");
    const types = ["branco", "azul", "dourado", "vermelho"];
    const regular = types.map((type) => {
        const buttons = grid?.querySelectorAll(`.chest-card [data-act="openChest"][data-k="${type}"]`);
        return buttons?.length === 1 ? count(buttons[0].closest(".chest-card").querySelector(".bxc-n")) : null;
    });
    const divineCards = grid?.querySelectorAll(".chest-card.dv-cc");
    if (!divineCards || divineCards.length > 1 || regular.includes(null)) return null;
    const divine = divineCards.length ? count(divineCards[0].querySelector(".bxc-n")) : 0;
    if (divine === null) return null;

    // A bandeja do jogo e o botão "Abrir todos" repetem os mesmos baús.
    const dungeonRows = [...document.querySelectorAll("#panel > .sec > .dchests > .dchest")];
    const dungeons = dungeonRows.map((row) => count(row.querySelector(":scope > span > .count")));
    if (dungeons.includes(null)) return null;
    const dungeonTotal = dungeons.reduce((sum, value) => sum + value, 0);
    if (dungeonTotal > 4294967295) return null;
    return [...regular, divine, dungeonTotal].join(",");
})()
