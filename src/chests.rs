use std::{cell::Cell, str::FromStr};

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

/// Last numbers a page script returned, ignoring answers from before a navigation.
#[derive(Default)]
pub struct Reading<V: Copy = u32, const N: usize = 6> {
    pub counts: Cell<Option<[V; N]>>,
    pending: Cell<bool>,
    generation: Cell<u64>,
}

impl<V: Copy + FromStr, const N: usize> Reading<V, N> {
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
                    .collect::<Result<Vec<V>, _>>()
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

    #[cfg(test)]
    pub fn details(&self, readings: &[Option<Counts>]) -> String {
        self.details_for(readings, &(0..readings.len()).collect::<Vec<_>>())
    }

    pub fn details_for(&self, readings: &[Option<Counts>], indices: &[usize]) -> String {
        let mut lines = vec![self.label(), String::new()];
        for (index, counts) in readings.iter().enumerate() {
            let value = counts.map_or_else(
                || "indisponível".into(),
                |counts| describe(&counts.map(u64::from)),
            );
            lines.push(format!("Conta {}: {value}", indices[index] + 1));
        }
        if self.covered > 0 {
            lines.push(String::new());
            lines.push(format!("Por tipo: {}", describe(&self.total)));
        }
        lines.push(String::new());
        lines.push("Contagem do último salvamento do jogo. Os Baús Divinos só entram com a aba Baús aberta na conta.".into());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_zero_as_covered_but_excludes_missing_accounts() {
        let readings = [Some([0; 6]), None, Some([2, 3, 0, 0, 1, 4]), None];
        let summary = Summary::of(&readings);
        assert_eq!(summary.label(), "Baús: 10 parcial (2/4)");
        assert!(summary.details(&readings).contains("Conta 1: 0"));
        assert!(summary.details(&readings).contains("Conta 2: indisponível"));
        assert!(summary.details(&readings).contains("Masmorra: 4"));
    }

    #[test]
    fn ignores_results_from_before_navigation() {
        let reading = Reading::<u32, 6>::default();
        let old = reading.start().unwrap();
        reading.invalidate();
        let current = reading.start().unwrap();
        reading.finish(old, Some(r#""9,9,9,9,9,9""#));
        assert_eq!(reading.counts.get(), None);
        assert!(reading.start().is_none());
        reading.finish(current, Some(r#""1,0,0,0,0,0""#));
        assert_eq!(reading.counts.get(), Some([1, 0, 0, 0, 0, 0]));
        reading.finish(reading.start().unwrap(), Some("null"));
        assert_eq!(reading.counts.get(), None);
    }
}

#[cfg(test)]
mod selection_tests {
    use super::*;

    #[test]
    fn details_keep_original_account_numbers() {
        let readings = [None, None];
        let details = Summary::of(&readings).details_for(&readings, &[0, 3]);
        assert!(details.contains("Conta 1:") && details.contains("Conta 4:"));
        assert!(!details.contains("Conta 2:") && !details.contains("Conta 3:"));
        assert!(Summary::of(&readings).label().contains("0/2"));
    }
}
