use chrono::{Local, TimeZone};
use cowch_core::markdown::render;
use cowch_core::{PlayerRow, RankRange, Role, Scoreboard, Side, Team};

#[test]
fn renders_board_with_self_row_rank_and_unreadable_cells() {
    let me = PlayerRow {
        name: Some("Player1".into()),
        role: Some(Role::Support),
        hero: Some("Ana".into()),
        is_self: true,
        eliminations: Some(4),
        assists: Some(18),
        deaths: Some(3),
        damage: Some(2104),
        healing: Some(9870),
        mitigation: Some(0),
    };
    let unread = PlayerRow { name: Some("Enemy1".into()), role: Some(Role::Tank), ..Default::default() };
    let board = Scoreboard {
        captured_at: Local.with_ymd_and_hms(2026, 12, 27, 21, 4, 0).unwrap(),
        source: "shots/ScreenShot_1.png".into(),
        teams: [
            Team { side: Side::Allies, players: vec![me] },
            Team { side: Side::Enemies, players: vec![unread] },
        ],
        rank_range: Some(RankRange { low: "Gold 3".into(), high: "Platinum 1".into() }),
        hero_stats: vec![("WEAPON ACCURACY".into(), "61%".into())],
    };

    let expected = "\
## Scoreboard 2026-12-27 21:04

source: `ScreenShot_1.png`

rank range: Gold 3 – Platinum 1

| Team | Role | Player | Hero | You | E | A | D | DMG | H | MIT |
|---|---|---|---|:-:|--:|--:|--:|--:|--:|--:|
| Allies | Support | Player1 | Ana | ✓ | 4 | 18 | 3 | 2104 | 9870 | 0 |
| Enemies | Tank | Enemy1 | ? |  | ? | ? | ? | ? | ? | ? |

### Hero stats

- WEAPON ACCURACY: 61%
";
    assert_eq!(render(&board), expected);
}
