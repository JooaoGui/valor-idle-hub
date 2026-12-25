(() => {
    // Só leitura do save que o jogo já grava neste navegador (a cada ~30 s).
    const chip = document.querySelector("#acctChip");
    if (!chip?.checkVisibility({ visibilityProperty: true, opacityProperty: true })) return null;
    let save = null;
    for (const key of Object.keys(localStorage)) {
        if (!/^valor-idle-save-v1(:[^:]+)?$/.test(key)) continue;
        try {
            const value = JSON.parse(localStorage.getItem(key));
            if (value?.heroes && (!save || (value.savedAt || 0) > (save.savedAt || 0))) save = value;
        } catch { /* save incompleto: ignora */ }
    }
    if (!save) return null;
    const whole = (value) => (Number.isFinite(value) ? Math.max(0, Math.floor(value)) : 0);
    const now = Date.now();
    const chests = save.chests || {};
    return [
        whole(save.prog?.cur), whole(save.prog?.max),
        whole((save.stats?.xpRate || 0) * 60), whole((save.stats?.goldRate || 0) * 3600),
        whole(save.gold), whole(save.items?.length), whole(save.invCap),
        whole(save.heroes.length), whole(save.heroCap),
        whole(((save.vipEnd || 0) - now) / 60000), whole((now - (save.savedAt || now)) / 60000),
        save.set?.eco ? 1 : 0,
        whole(chests.branco), whole(chests.azul), whole(chests.dourado), whole(chests.vermelho),
        whole(save.dchests?.length),
    ].map((value) => Math.min(value, Number.MAX_SAFE_INTEGER)).join(",");
})()
