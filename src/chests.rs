use std::cell::Cell;

pub const SCRIPT: &str = include_str!("chests.js");
const TYPES: [&str; 6] = [
    "Brancos",
    "Azuis",
    "Dourados",
    "Vermelhos",
    "Divinos",
    "Masmorra",
];
pub type Counts = [u32; TYPES.len()];

#[derive(Default)]
pub struct Reading {
    pub counts: Cell<Option<Counts>>,
    pending: Cell<bool>,
    generation: Cell<u64>,
}

impl Reading {
    pub fn invalidate(&self) {
        self.counts.set(None);
        self.generation.set(self.generation.get().wrapping_add(1));
        self.pending.set(false);
    }

    pub fn start(&self) -> Option<u64> {
        (!self.pending.replace(true)).then(|| self.generation.get())
    }

    pub fn finish(&self, generation: u64, value: Option<&str>) {
        if generation == self.generation.get() {
            self.pending.set(false);
            let counts = value.and_then(|value| {
                let value = value.strip_prefix('"')?.strip_suffix('"')?;
                let values = value
                    .split(',')
                    .map(str::parse)
                    .collect::<Result<Vec<_>, _>>()
                    .ok()?;
                values.try_into().ok()
            });
            self.counts.set(counts);
        }
    }
}

pub struct Summary {
    total: [u64; TYPES.len()],
    covered: usize,
    accounts: usize,
}

impl Summary {
    pub fn of(readings: &[Option<Counts>]) -> Self {
        let mut total = [0; TYPES.len()];
        let mut covered = 0;
        for counts in readings.iter().flatten() {
            covered += 1;
            for (sum, value) in total.iter_mut().zip(counts) {
                *sum += u64::from(*value);
            }
        }
        Self {
            total,
            covered,
            accounts: readings.len(),
        }
    }

    pub fn label(&self) -> String {
        let coverage = format!("{}/{}", self.covered, self.accounts);
        match self.covered {
            0 => format!("Baús: indisponível ({coverage})"),
            covered if covered == self.accounts => {
                format!("Baús: {} ({coverage})", self.total.iter().sum::<u64>())
            }
            _ => format!(
                "Baús: {} parcial ({coverage})",
                self.total.iter().sum::<u64>()
            ),
        }
    }

    pub fn details(&self, readings: &[Option<Counts>]) -> String {
        let mut lines = vec![self.label(), String::new()];
        for (index, counts) in readings.iter().enumerate() {
            let value = counts.map_or_else(
                || "indisponível".into(),
                |counts| describe(&counts.map(u64::from)),
            );
            lines.push(format!("Conta {}: {value}", index + 1));
        }
        if self.covered > 0 {
            lines.push(String::new());
            lines.push(format!("Por tipo: {}", describe(&self.total)));
        }
        lines.push(String::new());
        lines.push("Abra a aba Baús do jogo em cada conta para atualizar a leitura.".into());
        lines.join("\n")
    }
}

fn describe(counts: &[u64; TYPES.len()]) -> String {
    let values = TYPES
        .iter()
        .zip(counts)
        .filter(|(_, value)| **value > 0)
        .map(|(label, value)| format!("{label}: {value}"))
        .collect::<Vec<_>>();
    let total: u64 = counts.iter().sum();
    if values.is_empty() {
        "0".into()
    } else {
        format!("{total} ({})", values.join(", "))
    }
}
