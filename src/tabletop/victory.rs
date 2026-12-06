//! Selected open emblems and hover-only victory arithmetic.
//! All decoration is authored in VectorCraft; the game owns the facts.
use super::*;

#[derive(Component)]
pub(super) struct Tag;

#[derive(Component, Clone, serde::Serialize, PartialEq)]
pub(super) struct Shown {
    pub faction: Faction,
    pub title: String,
    pub formula: String,
    pub rows: Vec<(String, String)>,
    pub conditions: Vec<String>,
    pub bounds: [f32; 4],
}

fn center(faction: Faction) -> f32 {
    780. + 120. * faction.index() as f32
}
fn signed(value: i16) -> String {
    if value > 0 {
        format!("+{value}")
    } else {
        value.to_string()
    }
}
pub(super) fn color(faction: Faction) -> Color {
    // The selected faction identity palette never signals winning/losing.
    match faction {
        Faction::Government => palette::GOVERNMENT,
        Faction::M26 => palette::M26,
        Faction::Directorio => palette::DIRECTORIO,
        Faction::Syndicate => palette::SYNDICATE,
    }
}

pub(super) fn header(
    commands: &mut Commands,
    art: &Art,
    view: &crate::Observation,
    scale: f32,
    offset: Vec2,
) {
    for standing in &view.standings {
        let faction = standing.faction;
        let x = center(faction);
        let emblem = picture(
            commands,
            art,
            &format!("atlas-victory-icon-{}.png", faction.slug()),
            [x - 22., 18., 44., 44.],
            scale,
            offset,
            2,
        );
        commands
            .entity(emblem)
            .insert(areas::Part(format!("standing-{}", faction.slug())));
        let margin = text(
            commands,
            art,
            signed(standing.margin),
            x - 50.,
            64.,
            100.,
            40.,
            scale,
            offset,
            2,
        );
        commands.entity(margin).insert((
            StandingText(faction),
            TextLayout::justify(Justify::Center),
            areas::Part(format!("standing-{}-margin", faction.slug())),
        ));
        // Contiguous hit rectangles expose icon and margin through real picking.
        for (name, top, height) in [("standing", 8., 56.), ("margin", 64., 52.)] {
            commands
                .spawn((
                    UiRoot,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(offset.x + (x - 52.) * scale),
                        top: px(offset.y + top * scale),
                        width: px(104. * scale),
                        height: px(height * scale),
                        ..default()
                    },
                    GlobalZIndex(3),
                    Control {
                        name: format!("{name}:{}", faction.index()),
                        choice: false,
                        action: Action::Standing(faction),
                    },
                ))
                .observe(click);
        }
    }
}

fn content(view: &crate::Observation, faction: Faction) -> Shown {
    let standing = &view.standings[faction.index()];
    let mut rows = vec![];
    let mut bases = 0;
    // Render the model's contributing public facts directly. This is not a
    // parser of Standing's prose, nor an alternate source of totals/margins.
    for space in &view.spaces {
        let opinion = space.opinion_contribution();
        let (multiplier, value) = match faction {
            Faction::Government => (opinion.support_multiplier, opinion.support),
            Faction::M26 => (opinion.opposition_multiplier, opinion.opposition),
            Faction::Directorio => {
                if space.control() == Some(faction) {
                    (1, i16::from(space.population))
                } else {
                    (0, 0)
                }
            }
            Faction::Syndicate => (0, 0),
        };
        if value > 0 {
            rows.push((
                space.name.clone(),
                format!("{} × {multiplier} = {value}", space.population),
            ));
        }
        for piece in &space.pieces {
            if piece.faction != faction {
                continue;
            }
            if matches!(faction, Faction::M26 | Faction::Directorio) && piece.kind == Kind::Base {
                bases += piece.count as i16;
                rows.push((format!("{} Base", space.name), piece.count.to_string()));
            }
            if faction == Faction::Syndicate
                && piece.kind == Kind::Casino
                && piece.state == State::Open
            {
                rows.push((
                    space.name.clone(),
                    format!(
                        "{} {}",
                        piece.count,
                        if piece.count == 1 {
                            "Casino"
                        } else {
                            "Casinos"
                        }
                    ),
                ));
            }
        }
    }
    let score = standing.score;
    let margin = signed(standing.margin);
    let formula = match faction {
        Faction::Government => format!("{score} Support − 18 = {margin}"),
        Faction::M26 => format!(
            "{} Opposition + {bases} {} − 15 = {margin}",
            score - bases,
            if bases == 1 { "Base" } else { "Bases" }
        ),
        Faction::Directorio => format!(
            "{} Controlled pop. + {bases} Bases − 9 = {margin}",
            score - bases
        ),
        Faction::Syndicate => format!(
            "Lower of {} and {} = {margin}",
            signed(score - 7),
            signed(view.resources[3] as i16 - 30)
        ),
    };
    let met = |yes| if yes { "met" } else { "not met" };
    let conditions = match faction {
        Faction::Government => {
            let cities = view
                .spaces
                .iter()
                .filter(|s| s.terrain == Terrain::City)
                .collect::<Vec<_>>();
            let active = cities.iter().filter(|s| s.support == 2).count();
            let mut lines = vec![
                format!("Support >18 · {}", met(score > 18)),
                format!(
                    "All Cities Active Support · {active}/{} · {}",
                    cities.len(),
                    met(active == cities.len())
                ),
            ];
            lines.extend(
                cities
                    .iter()
                    .filter(|s| s.support != 2)
                    .map(|s| format!("Still needed: {}", s.name)),
            );
            lines
        }
        Faction::M26 => vec![format!("Opposition + Bases >15 · {}", met(score > 15))],
        Faction::Directorio => vec![format!("Controlled pop. + Bases >9 · {}", met(score > 9))],
        Faction::Syndicate => vec![
            format!(
                "Open Casinos >7 · {score} − 7 = {} · {}",
                signed(score - 7),
                met(score > 7)
            ),
            format!(
                "Resources >30 · {} − 30 = {} · {}",
                view.resources[3],
                signed(view.resources[3] as i16 - 30),
                met(view.resources[3] > 30)
            ),
            "Both conditions are required.".into(),
        ],
    };
    // Resources are on the top display's ledger (#46) and Available Forces on theirs
    // (#157); Syndicate's Resources stay in its calculation because they are a victory
    // condition.
    Shown {
        faction,
        title: faction.name().into(),
        formula,
        rows,
        conditions,
        bounds: [0.; 4],
    }
}

/// The top of the conditions' caption, below the contribution rows, in reference
/// pixels from the tag's top.
fn condition_top(shown: &Shown) -> f32 {
    160. + shown.rows.len() as f32 * 28.
}

/// The tag ends 32 below its last condition line, the margin the Available footer
/// left below itself until the ledger took its counts (#161).
fn height(shown: &Shown) -> f32 {
    condition_top(shown) + 28. + shown.conditions.len() as f32 * 27. + 32.
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    mut commands: Commands,
    play: Res<Play>,
    ui: Res<Interface>,
    art: Res<Art>,
    window: Single<&Window, With<PrimaryWindow>>,
    // The tag's parts carry `Tag` too; despawning the roots takes them with it.
    roots: Query<Entity, (With<Tag>, Without<ChildOf>)>,
    mut previous: Local<Option<Shown>>,
) {
    let scale = reference_pixel(&window);
    let offset = Vec2::new((window.width() - WIDTH * scale) / 2., 0.);
    let standing = ui.hover.visible().and_then(|target| match target {
        Target::Standing(faction) => Some(faction),
        Target::Top(_)
        | Target::Choice(_)
        | Target::Sequence(_)
        | Target::Card(_)
        | Target::Pile(_) => None,
    });
    let shown = standing.map(|faction| {
        let mut shown = content(&play.game().observe(), *faction);
        let height = height(&shown);
        let x = (center(*faction) - 234.).clamp(40., WIDTH - 508.);
        shown.bounds = [
            offset.x + x * scale,
            offset.y + 120. * scale,
            offset.x + (x + 468.) * scale,
            offset.y + (120. + height) * scale,
        ];
        shown
    });
    if *previous == shown {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    *previous = shown.clone();
    let Some(shown) = shown else {
        return;
    };
    let [x, y, right, bottom] = shown.bounds;
    let cue = picture(
        &mut commands,
        &art,
        "atlas-victory-hover.png",
        [center(shown.faction) - 52., 4., 104., 112.],
        scale,
        offset,
        1,
    );
    commands
        .entity(cue)
        .remove::<UiRoot>()
        .insert((Tag, layers::Beneath));
    let plate = picture(
        &mut commands,
        &art,
        &format!("atlas-victory-tag-{}.png", shown.faction.slug()),
        [x, y, right - x, bottom - y],
        1.,
        Vec2::ZERO,
        7,
    );
    // Plate, rules and text on one layer, so nothing draws between them (#354).
    let layer = layers::layer(&mut commands, 9, Tag);
    layers::onto(&mut commands, layer, plate, 7);
    commands.entity(plate).insert(Tag);
    let mut words = |content: Prose, left: f32, top: f32, width: f32, size: f32, ink: Color| {
        let entity = text(
            &mut commands,
            &art,
            content,
            x + left * scale,
            y + top * scale,
            width * scale,
            size * scale,
            1.,
            Vec2::ZERO,
            9,
        );
        layers::onto(&mut commands, layer, entity, 9);
        commands.entity(entity).insert((Tag, TextColor(ink)));
    };
    // The VectorCraft-authored tag's own text colours, which foundation 4 keeps until a
    // layout decision reopens it (#53). They are not declared as `Atlas` variables: the
    // ink differs from `ink`, and `quiet` only happens to equal `ink-secondary`.
    let ink = Color::srgb_u8(30, 50, 57); // own colour: victory tag, above
    let quiet = Color::srgb_u8(83, 106, 109); // own colour: victory tag, above
    // The title introduces the faction, so it keeps its name.
    words(Prose::named(&shown.title), 24., 18., 420., 27., ink);
    words(
        (&shown.formula).into(),
        24.,
        59.,
        420.,
        20.,
        color(shown.faction),
    );
    words(
        if shown.faction == Faction::Syndicate {
            "OPEN CASINOS"
        } else {
            "SCORE CONTRIBUTIONS"
        }
        .into(),
        24.,
        112.,
        420.,
        13.,
        quiet,
    );
    for (index, (label, value)) in shown.rows.iter().enumerate() {
        let top = 140. + index as f32 * 28.;
        words(label.into(), 24., top, 270., 18., ink);
        words(value.into(), 300., top, 144., 18., quiet);
    }
    let condition_top = condition_top(&shown);
    words(
        "AT THE NEXT PROPAGANDA CHECK".into(),
        24.,
        condition_top,
        420.,
        13.,
        quiet,
    );
    for (index, line) in shown.conditions.iter().enumerate() {
        words(
            line.into(),
            24.,
            condition_top + 28. + index as f32 * 27.,
            420.,
            18.,
            ink,
        );
    }
    for top in [98., condition_top - 14.] {
        let rule = picture(
            &mut commands,
            &art,
            "atlas-victory-rule.png",
            [x + 24. * scale, y + top * scale, 420. * scale, scale],
            1.,
            Vec2::ZERO,
            8,
        );
        layers::onto(&mut commands, layer, rule, 8);
        commands.entity(rule).insert(Tag);
    }
    commands.entity(plate).insert(shown);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tag_leaves_counts_to_the_ledgers_but_syndicate_keeps_its_condition() {
        let view = crate::terror_chosen(crate::Game::opening()).observe();
        for faction in Faction::ALL {
            let shown = content(&view, faction);
            // What the seat reports of the tag: no footer, and no Available count.
            let reported = serde_json::to_value(&shown).unwrap();
            assert!(reported.get("footer").is_none(), "{reported}");
            assert!(!reported.to_string().contains("Available"), "{reported}");
            // Closed up: the height the tag had before #161, with its one-line footer
            // (246, then 28 per row, 27 per condition and 23 per footer line), less
            // the footer's line and the 26 gap above it. The native victory
            // regression checks the drawn plate's foot against its last condition.
            let before =
                246. + shown.rows.len() as f32 * 28. + shown.conditions.len() as f32 * 27. + 23.;
            assert_eq!(height(&shown), before - 49.);
        }
        assert!(
            content(&view, Faction::Syndicate)
                .conditions
                .iter()
                .any(|line| line.starts_with("Resources >30 · 15 − 30"))
        );
    }

    #[test]
    fn victory_breakdown_lists_worked_r_1_6_3_contributions_for_all_factions() {
        let view = crate::Game::opening().observe();
        let govt = content(&view, Faction::Government);
        assert_eq!(govt.formula, "16 Support − 18 = -2");
        assert_eq!(
            govt.rows,
            vec![
                ("Havana".into(), "6 × 2 = 12".into()),
                ("Camagüey City".into(), "1 × 1 = 1".into()),
                ("Pinar del Río".into(), "1 × 2 = 2".into()),
                ("La Habana".into(), "1 × 1 = 1".into()),
            ]
        );
        let m26 = content(&view, Faction::M26);
        assert_eq!(m26.formula, "6 Opposition + 1 Base − 15 = -8");
        assert_eq!(
            m26.rows,
            vec![
                ("Matanzas".into(), "1 × 1 = 1".into()),
                ("Camagüey Province".into(), "1 × 1 = 1".into()),
                ("Oriente".into(), "2 × 1 = 2".into()),
                ("Sierra Maestra".into(), "1 × 2 = 2".into()),
                ("Sierra Maestra Base".into(), "1".into()),
            ]
        );
        let dr = content(&view, Faction::Directorio);
        assert_eq!(dr.formula, "1 Controlled pop. + 0 Bases − 9 = -8");
        assert_eq!(
            dr.rows,
            vec![("Camagüey Province".into(), "1 × 1 = 1".into())]
        );
        let syn = content(&view, Faction::Syndicate);
        assert_eq!(syn.formula, "Lower of -4 and -15 = -15");
        assert_eq!(
            syn.rows,
            vec![
                ("Havana".into(), "1 Casino".into()),
                ("Pinar del Río".into(), "1 Casino".into()),
                ("La Habana".into(), "1 Casino".into()),
            ]
        );
    }
}
