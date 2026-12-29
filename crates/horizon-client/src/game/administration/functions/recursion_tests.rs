//! `CallFunction.execute` has no depth limit, only the command quota stops a
//! recursion; `execute if function #tag` runs the tag in an isolated frame
//! that a `return` discards (`ExecuteCommand.addIsolatedCall`, `Frame.discard`);
//! `return run` hands its command's result to the frame (`ChainModifiers.isReturn`).
use super::*;
use horizon_client::datapack::FunctionLine;

fn add_function(game: &mut Game<'_>, id: &str, lines: &[&str]) {
    game.fns.store.functions.insert(
        id.into(),
        Function {
            id: id.into(),
            lines: lines
                .iter()
                .map(|l| FunctionLine::Command((*l).into()))
                .collect(),
            parameters: Vec::new(),
        },
    );
}

fn run(game: &mut Game<'_>, line: &str) {
    game.exec = ExecState::default();
    let source = game.player_source();
    let _ = game.execute_line(line, source);
}

fn score(game: &Game<'_>, holder: &str) -> Option<i32> {
    game.score.board.score(holder, "t").map(|s| s.value)
}

fn game<'a>(resources: &'a mut Option<std::sync::Arc<crate::game::Resources>>) -> Game<'a> {
    let mut game = crate::game::native_machines::tests::server_game(resources);
    game.build_registries();
    game.set_allow_commands(true);
    game.fns.loaded = true;
    run(&mut game, "scoreboard objectives add t dummy");
    game
}

#[test]
#[ignore = "daily"]
fn a_deep_recursion_runs_to_its_end_and_a_runaway_one_ends_at_the_quota_or_the_native_bound() {
    // The call nests on the native stack, which the thread that runs commands
    // reserves guest-sized; libtest's own thread is far too small for it.
    horizon_guest_stack::run_on_guest_stack(deep_recursion);
}

fn deep_recursion() {
    let mut resources = None;
    let mut game = game(&mut resources);
    add_function(
        &mut game,
        "t:countdown",
        &[
            "scoreboard players remove #n t 1",
            "execute if score #n t matches 1.. run function t:countdown",
        ],
    );
    run(&mut game, "scoreboard players set #n t 300");
    run(&mut game, "function t:countdown");
    assert_eq!(score(&game, "#n"), Some(0));

    // An unconditional recursion: on a test thread's stack it would overflow
    // long before the quota without the guest-sized stack.
    add_function(
        &mut game,
        "t:runaway",
        &["scoreboard players add #r t 1", "function t:runaway"],
    );
    // A quota below the native bound still stops the recursion.
    run(&mut game, "gamerule max_command_sequence_length 4000");
    run(&mut game, "function t:runaway");
    assert_eq!(score(&game, "#r"), Some(2000));

    // A quota above it stops at the native bound instead: 128 MiB of guest
    // stack at the 16 KiB per-level budget. Without that bound this reaches
    // 10000 (safe here), and the default 65536 would overflow the stack.
    run(&mut game, "scoreboard players set #r t 0");
    run(&mut game, "gamerule max_command_sequence_length 20000");
    run(&mut game, "function t:runaway");
    assert_eq!(score(&game, "#r"), Some(8192));
}

#[test]
#[ignore = "daily"]
fn a_function_tag_condition_stops_at_its_first_return() {
    let mut resources = None;
    let mut game = game(&mut resources);
    add_function(&mut game, "t:first", &["return 1"]);
    add_function(&mut game, "t:second", &["scoreboard players add #c t 1"]);
    add_function(
        &mut game,
        "t:failing",
        &["scoreboard players add #failing t 1", "return fail"],
    );
    add_function(&mut game, "t:third", &["scoreboard players add #third t 1"]);
    let tag = |ids: &[&str]| {
        ids.iter()
            .map(|id| ((*id).to_owned(), true, false))
            .collect()
    };
    let tags = &mut game.fns.store.function_tags;
    tags.insert("t:p".into(), tag(&["t:first", "t:second"]));
    tags.insert("t:r".into(), tag(&["t:failing", "t:third"]));

    run(
        &mut game,
        "execute if function #t:p run scoreboard players set #ok t 1",
    );
    assert_eq!((score(&game, "#c"), score(&game, "#ok")), (None, Some(1)));

    // `return fail` discards the frame too, and its 0 is what `unless` tests.
    run(
        &mut game,
        "execute unless function #t:r run scoreboard players set #kept t 1",
    );
    assert_eq!(
        [
            score(&game, "#failing"),
            score(&game, "#third"),
            score(&game, "#kept")
        ],
        [Some(1), None, Some(1)]
    );
}

/// What `function <name>` stores: its `(result, success)`, and 31 and 17 when it tells nothing.
fn stored(game: &mut Game<'_>, name: &str) -> (Option<i32>, Option<i32>) {
    run(game, "scoreboard players set #r t 31");
    run(game, "scoreboard players set #s t 17");
    run(
        game,
        &format!("execute store result score #r t store success score #s t run function {name}"),
    );
    (score(game, "#r"), score(game, "#s"))
}

const NOTHING_TOLD: (Option<i32>, Option<i32>) = (Some(31), Some(17));
const FAILED: (Option<i32>, Option<i32>) = (Some(0), Some(0));

/// Two markers tagged `a`, the first of them also `one`.
fn two_markers(game: &mut Game<'_>) {
    let chunk = horizon_client::chunk::Chunk::empty(0, 0);
    game.world.chunks.insert((0, 0), std::sync::Arc::new(chunk));
    game.block_ticks
        .add_empty_chunk(horizon_core::position::ChunkPos::new(0, 0))
        .unwrap();
    run(game, "forceload add 0 0");
    for tags in [r#""a","one""#, r#""a""#] {
        run(
            game,
            &format!("summon marker 8.5 200 8.5 {{Tags:[{tags}]}}"),
        );
    }
    run(game, "execute store result score #a t if entity @e[tag=a]");
    assert_eq!(score(game, "#a"), Some(2), "both markers are there");
}

#[test]
#[ignore = "daily"]
fn return_run_fails_its_function_when_the_command_does_not_run() {
    let mut resources = None;
    let mut game = game(&mut resources);
    for (id, line) in [
        // `BuildContexts.execute`: no source left is `FallthroughTask`.
        (
            "t:nobody",
            "return run execute as @e[tag=nobody] run return 5",
        ),
        (
            "t:condition",
            "return run execute if score #r t matches 99 run return 5",
        ),
        ("t:test", "return run execute if score #r t matches 99"),
        ("t:fail", "return run return fail"),
        ("t:silent", "return run function t:empty"),
        ("t:five", "return run return run return 5"),
        (
            "t:here",
            "return run execute if score #r t matches 31 run return 6",
        ),
        // The error is the source's own, and the frame hears nothing of it.
        ("t:unknown", "return run function t:missing"),
    ] {
        add_function(&mut game, id, &[line, "scoreboard players add #after t 1"]);
    }
    add_function(&mut game, "t:empty", &["scoreboard players add #empty t 1"]);
    for name in ["t:nobody", "t:condition", "t:test", "t:fail", "t:silent"] {
        assert_eq!(stored(&mut game, name), FAILED, "{name}");
    }
    assert_eq!(score(&game, "#empty"), Some(1));
    assert_eq!(stored(&mut game, "t:five"), (Some(5), Some(1)));
    assert_eq!(stored(&mut game, "t:here"), (Some(6), Some(1)));
    assert_eq!(stored(&mut game, "t:unknown"), NOTHING_TOLD);
    assert_eq!(
        score(&game, "#after"),
        None,
        "a `return run` ends its function"
    );

    // A condition's function that returns through `return run` is not the outer chain's command.
    add_function(&mut game, "t:zero", &["return run return 0"]);
    add_function(
        &mut game,
        "t:guarded",
        &["return run execute if function t:zero run return 5"],
    );
    assert_eq!(stored(&mut game, "t:guarded"), FAILED);
}

#[test]
#[ignore = "daily"]
fn return_run_runs_for_the_first_source_that_reaches_the_command() {
    let mut resources = None;
    let mut game = game(&mut resources);
    two_markers(&mut game);
    add_function(
        &mut game,
        "t:each",
        &["return run execute as @e[tag=a] run scoreboard players add #each t 1"],
    );
    assert_eq!(stored(&mut game, "t:each"), (Some(1), Some(1)));
    assert_eq!(score(&game, "#each"), Some(1));

    // The first source the nested chain keeps, not the first of the outer one.
    add_function(
        &mut game,
        "t:kept",
        &[
            "return run execute as @e[tag=a] run execute unless entity @s[tag=one] run scoreboard players add #kept t 3",
        ],
    );
    assert_eq!(stored(&mut game, "t:kept"), (Some(3), Some(1)));

    // Without `return run` every source runs it.
    run(
        &mut game,
        "execute as @e[tag=a] run scoreboard players add #all t 1",
    );
    assert_eq!(score(&game, "#all"), Some(2));
}

#[test]
#[ignore = "daily"]
fn return_run_ends_a_function_tag_at_its_first_return() {
    let mut resources = None;
    let mut game = game(&mut resources);
    add_function(&mut game, "t:quiet", &["scoreboard players add #quiet t 1"]);
    add_function(&mut game, "t:two", &["return 2"]);
    add_function(
        &mut game,
        "t:late",
        &["scoreboard players add #late t 1", "return 40"],
    );
    game.fns.store.function_tags.insert(
        "t:all".into(),
        ["t:quiet", "t:two", "t:late"]
            .map(|id| (id.to_owned(), true, false))
            .into(),
    );
    add_function(&mut game, "t:tagged", &["return run function #t:all"]);
    assert_eq!(stored(&mut game, "t:tagged"), (Some(2), Some(1)));
    assert_eq!(
        (score(&game, "#quiet"), score(&game, "#late")),
        (Some(1), None)
    );

    // `queueFunctionsNoReturn` runs them all and adds up what they return.
    assert_eq!(stored(&mut game, "#t:all"), (Some(42), Some(1)));
    assert_eq!(score(&game, "#late"), Some(1));
}

#[test]
#[ignore = "daily"]
fn a_failing_modifier_drops_its_own_source_from_a_fork() {
    let mut resources = None;
    let mut game = game(&mut resources);
    two_markers(&mut game);
    // `store ... entity` finds nobody for the second marker, whose error stays silent.
    run(
        &mut game,
        "execute as @e[tag=a] store result entity @s[tag=one] data.n int 1 run scoreboard players add #ran t 1",
    );
    assert_eq!(score(&game, "#ran"), Some(1));

    // Before any fork the error ends the command.
    let source = game.player_source();
    game.exec = ExecState::default();
    assert!(
        game.execute_line(
            "execute store result entity @e[tag=nobody,limit=1] data.n int 1 run scoreboard players add #ran t 1",
            source,
        )
        .is_err()
    );
    assert_eq!(score(&game, "#ran"), Some(1));
}
