use crate::chests::{Counts, Reading};

pub const SCRIPT: &str = include_str!("status.js");
const FIELDS: usize = 17;
pub type Raw = Reading<u64, FIELDS>;

const DIFFICULTIES: [&str; 10] = [
    "Normal", "Difícil", "Pesadelo", "Tormenta", "Inferno", "Eclipse", "Abismo", "Ruína", "Caos",
    "Vazio",
];
/// The game saves about every 30 s, so a few minutes without a save means it stopped.
const STALE_MINUTES: u64 = 3;

#[derive(Clone, Copy)]
pub struct Status {
    stage: u64,
    best: u64,
    xp_minute: u64,
    gold_hour: u64,
    gold: u64,
    items: u64,
    item_cap: u64,
    heroes: u64,
    hero_cap: u64,
    vip_minutes: u64,
    age_minutes: u64,
    economy: bool,
    chests: [u64; 5],
}

impl From<[u64; FIELDS]> for Status {
    fn from(v: [u64; FIELDS]) -> Self {
        Self {
            stage: v[0],
            best: v[1],
            xp_minute: v[2],
            gold_hour: v[3],
            gold: v[4],
            items: v[5],
            item_cap: v[6],
            heroes: v[7],
            hero_cap: v[8],
            vip_minutes: v[9],
            age_minutes: v[10],
            economy: v[11] == 1,
            chests: [v[12], v[13], v[14], v[15], v[16]],
        }
    }
}

impl Status {
    /// Divine chests are kept only by the server, so they count as zero here.
    pub fn chest_counts(&self) -> Counts {
        let [white, blue, gold, red, dungeon] =
            self.chests.map(|n| u32::try_from(n).unwrap_or(u32::MAX));
        [white, blue, gold, red, 0, dungeon]
    }

    fn alerts(&self) -> Vec<String> {
        let mut alerts = Vec::new();
        if self.age_minutes >= STALE_MINUTES {
            alerts.push(format!("sem salvar há {}", duration(self.age_minutes)));
        }
        if nearly_full(self.items, self.item_cap) {
            alerts.push("inventário quase cheio".into());
        }
        if nearly_full(self.heroes, self.hero_cap) {
            alerts.push("vagas de heróis quase cheias".into());
        }
        if (1..24 * 60).contains(&self.vip_minutes) {
            alerts.push(format!("VIP acaba em {}", duration(self.vip_minutes)));
        }
        alerts
    }

    pub fn line(&self) -> String {
        let mut parts = Vec::new();
        let alerts = self.alerts();
        if !alerts.is_empty() {
            parts.push(format!("⚠ {}", alerts.join(", ")));
        }
        parts.push(stage(self.stage));
        parts.push(format!("{} EXP/min", short(self.xp_minute)));
        parts.push(format!("{} ouro", short(self.gold)));
        parts.push(format!("itens {}/{}", self.items, self.item_cap));
        if self.economy {
            parts.push("economia".into());
        }
        parts.join(" · ")
    }

    /// Data for the economy screen. Every text here is ours, so none needs escaping.
    pub fn showcase(&self, art: u32) -> String {
        let vip = match self.vip_minutes {
            0 => "não".into(),
            minutes => duration(minutes),
        };
        let chests = self
            .chests
            .iter()
            .fold(0u64, |sum, &n| sum.saturating_add(n));
        let cards = [
            ("EXP/min", short(self.xp_minute)),
            ("Ouro", short(self.gold)),
            ("Ouro/hora", short(self.gold_hour)),
            ("Fase", stage(self.stage)),
            ("Recorde", stage(self.best)),
            ("Itens", format!("{}/{}", self.items, self.item_cap)),
            ("Heróis", format!("{}/{}", self.heroes, self.hero_cap)),
            ("Baús", short(chests)),
            ("VIP", vip),
        ]
        .map(|(label, value)| format!("[\"{label}\",\"{value}\"]"))
        .join(",");
        format!(
            "{{\"art\":{art},\"alert\":\"{}\",\"cards\":[{cards}]}}",
            self.alerts().join(", ")
        )
    }

    fn details(&self) -> String {
        let vip = match self.vip_minutes {
            0 => "sem VIP".into(),
            minutes => format!("VIP {}", duration(minutes)),
        };
        let mut text = format!(
            "  Fase: {} (máxima: {})\n  {} EXP/min · {} ouro/h · {} de ouro\n  Itens {}/{} · Heróis {}/{} · {vip}",
            stage(self.stage),
            stage(self.best),
            short(self.xp_minute),
            short(self.gold_hour),
            short(self.gold),
            self.items,
            self.item_cap,
            self.heroes,
            self.hero_cap,
        );
        for alert in self.alerts() {
            text.push_str(&format!("\n  ⚠ {alert}"));
        }
        text
    }
}

pub fn summary(accounts: &[(String, Option<Status>)]) -> String {
    let mut blocks: Vec<String> = accounts
        .iter()
        .enumerate()
        .map(|(index, (name, status))| {
            let details = status.as_ref().map_or_else(
                || "  Sem leitura: entre no jogo e aguarde o primeiro salvamento.".into(),
                Status::details,
            );
            format!("{}. {name}\n{details}", index + 1)
        })
        .collect();
    let gold = accounts
        .iter()
        .filter_map(|(_, status)| status.map(|status| status.gold))
        .fold(0u64, u64::saturating_add);
    blocks.push(format!("Ouro somado: {}", short(gold)));
    blocks.push("Dados do último salvamento local do jogo (a cada 30 s, aproximadamente).".into());
    blocks.join("\n\n")
}

fn nearly_full(used: u64, cap: u64) -> bool {
    cap > 0 && used.saturating_mul(100) >= cap.saturating_mul(95)
}

fn stage(index: u64) -> String {
    let difficulty = DIFFICULTIES
        .get((index / 200) as usize)
        .copied()
        .unwrap_or("Dificuldade ?");
    format!("{difficulty} {}-{}", index % 200 / 10 + 1, index % 10 + 1)
}

fn duration(minutes: u64) -> String {
    match minutes {
        0..=59 => format!("{minutes} min"),
        60..=2879 => format!("{} h", minutes / 60),
        _ => format!("{} dias", minutes / 1440),
    }
}

fn short(value: u64) -> String {
    for (size, suffix) in [
        (1_000_000_000_000, " tri"),
        (1_000_000_000, " bi"),
        (1_000_000, "M"),
        (1_000, "K"),
    ] {
        if value >= size {
            let tenths = value / (size / 10);
            return format!("{},{}{suffix}", tenths / 10, tenths % 10);
        }
    }
    value.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> [u64; FIELDS] {
        [
            412, 599, 12_540, 90_000, 1_234_567, 180, 250, 40, 200, 41_760, 0, 1, 3, 2, 1, 0, 4,
        ]
    }

    #[test]
    fn line_shows_the_farm_at_a_glance() {
        assert_eq!(
            Status::from(sample()).line(),
            "Pesadelo 2-3 · 12,5K EXP/min · 1,2M ouro · itens 180/250 · economia"
        );
        assert_eq!(Status::from(sample()).chest_counts(), [3, 2, 1, 0, 0, 4]);
    }

    #[test]
    fn alerts_come_first_and_only_when_needed() {
        let mut values = sample();
        values[5] = 240;
        values[9] = 300;
        values[10] = 7;
        assert!(Status::from(values).line().starts_with(
            "⚠ sem salvar há 7 min, inventário quase cheio, VIP acaba em 5 h · Pesadelo"
        ));
        values = sample();
        values[6] = 0;
        assert!(!Status::from(values).line().contains('⚠'));
    }

    #[test]
    fn showcase_lists_the_farm_numbers() {
        let text = Status::from(sample()).showcase(3);
        assert!(
            text.starts_with(r#"{"art":3,"alert":"","cards":[["EXP/min","12,5K"],["Ouro","1,2M"]"#)
        );
        assert!(text.contains(r#"["Baús","10"],["VIP","29 dias"]]"#));
    }

    #[test]
    fn summary_keeps_accounts_without_a_reading() {
        let text = summary(&[
            ("Principal".into(), Some(sample().into())),
            ("Conta 2".into(), None),
        ]);
        assert!(text.contains("1. Principal\n  Fase: Pesadelo 2-3 (máxima: Pesadelo 20-10)"));
        assert!(text.contains("VIP 29 dias"));
        assert!(text.contains("2. Conta 2\n  Sem leitura"));
        assert!(text.contains("Ouro somado: 1,2M"));
    }
}
