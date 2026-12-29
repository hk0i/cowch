use crate::model::{PlayerRow, Scoreboard, Side};
use std::fmt::Display;

const UNREADABLE: &str = "?";

pub fn render(board: &Scoreboard) -> String {
    let source = board.source.file_name().unwrap_or_default().to_string_lossy();
    let mut out = format!(
        "## Scoreboard {}\n\nsource: `{source}`\n\n",
        board.captured_at.format("%Y-%m-%d %H:%M"),
    );
    if let Some(rank) = &board.rank_range {
        out += &format!("rank range: {} – {}\n\n", rank.low, rank.high);
    }
    out += "| Team | Role | Player | Hero | You | E | A | D | DMG | H | MIT |\n";
    out += "|---|---|---|---|:-:|--:|--:|--:|--:|--:|--:|\n";
    for team in &board.teams {
        for player in &team.players {
            out += &row(team.side, player);
        }
    }
    if !board.hero_stats.is_empty() {
        out += "\n### Hero stats\n\n";
        for (label, value) in &board.hero_stats {
            out += &format!("- {label}: {value}\n");
        }
    }
    out
}

fn row(side: Side, p: &PlayerRow) -> String {
    let cells = [
        side.label().to_string(),
        cell(p.role.map(|r| r.label())),
        cell(p.name.as_deref()),
        cell(p.hero.as_deref()),
        if p.is_self { "✓" } else { "" }.to_string(),
        cell(p.eliminations),
        cell(p.assists),
        cell(p.deaths),
        cell(p.damage),
        cell(p.healing),
        cell(p.mitigation),
    ];
    format!("| {} |\n", cells.join(" | "))
}

fn cell(value: Option<impl Display>) -> String {
    value.map_or_else(|| UNREADABLE.to_string(), |v| v.to_string())
}
