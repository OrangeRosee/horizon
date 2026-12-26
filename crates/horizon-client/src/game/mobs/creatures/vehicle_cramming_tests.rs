//! A mob among boats and minecarts takes cramming damage in the server's mob tick, as in a
//! minecart kill chamber (#29206).
use crate::game::{Game, native_machines::tests::server_game};
use horizon_client::{chunk::Chunk, gamerules::Value};
use horizon_core::position::ChunkPos;

const COW: &str = "minecraft:cow 8.5 100 8.5 {NoAI:1b,Age:0}";
const CART: &str = "minecraft:minecart 8.5 100 8.5";
/// A minecart that rides a pig.
const CARRIED: &str =
    "minecraft:pig 8.5 100 8.5 {NoAI:1b,Passengers:[{id:\"minecraft:minecart\"}]}";

/// Runs `test` in a level where the `summon` lines put a crowd, with `maxEntityCramming` at 3.
fn with_crowd<R>(summons: &[&str], test: impl FnOnce(&mut Game<'_>) -> R) -> R {
    let mut resources = None;
    let mut game = server_game(&mut resources);
    game.build_registries();
    game.set_allow_commands(true);
    game.world
        .chunks
        .insert((0, 0), std::sync::Arc::new(Chunk::empty(0, 0)));
    game.block_ticks
        .add_empty_chunk(ChunkPos::new(0, 0))
        .unwrap();
    assert!(game.run_command("fill 0 99 0 15 99 15 minecraft:stone"));
    assert!(game.ui.rules.set("max_entity_cramming", Value::Int(3)));
    for summon in summons {
        assert!(game.run_command(&format!("summon {summon}")), "{summon}");
    }
    test(&mut game)
}

/// How much of its health the cow loses at first, within 40 ticks.
fn first_hurt(game: &mut Game<'_>) -> f32 {
    let cow = |game: &Game<'_>| {
        let is_cow = |m: &&horizon_client::mobs::Mob| m.kind.id == "minecraft:cow";
        game.mobs.iter().find(is_cow).unwrap().health
    };
    let full = cow(game);
    for _ in 0..40 {
        game.world.game_time += 1;
        game.tick_creatures().unwrap();
        if cow(game) != full {
            break;
        }
    }
    full - cow(game)
}

#[test]
#[ignore = "daily"]
fn a_crowd_of_vehicles_hurts_a_mob() {
    let boat = "minecraft:oak_boat 8.5 100 8.5";
    let ridden = "minecraft:minecart 8.5 100 8.5 {Passengers:[{id:\"minecraft:pig\",NoAI:1b}]}";
    let riding =
        "minecraft:minecart 8.5 100 8.5 {Passengers:[{id:\"minecraft:cow\",NoAI:1b,Age:0}]}";
    for (name, summons, hurt) in [
        ("two minecarts", vec![COW, CART, CART], 0.0),
        ("three minecarts", vec![COW, CART, CART, CART], 6.0),
        ("two boats", vec![COW, boat, boat], 0.0),
        ("three boats", vec![COW, boat, boat, boat], 6.0),
        ("a rider is left out", vec![COW, CART, ridden], 0.0),
        ("its minecart is not", vec![COW, CART, CART, ridden], 6.0),
        ("nor the mob's own", vec![riding, CART, CART], 6.0),
        ("a minecart that rides is", vec![COW, CART, CARRIED], 0.0),
    ] {
        assert_eq!(with_crowd(&summons, first_hurt), hurt, "{name}");
    }
}

/// Getting off writes neither list that the vehicles' boxes are kept for.
#[test]
#[ignore = "daily"]
fn a_minecart_that_got_off_its_mob_fills_the_crowd() {
    with_crowd(&[COW, CART, CARRIED], |game| {
        assert_eq!(first_hurt(game), 0.0);
        let ids: Vec<u32> = game.carts.iter().map(|c| c.id).collect();
        let riding = ids.into_iter().find(|&id| game.vehicle_rides(id)).unwrap();
        let lists = [game.boats.stamp(), game.carts.stamp()];
        game.unlink_passenger(riding);
        assert!(lists == [game.boats.stamp(), game.carts.stamp()]);
        assert_eq!(first_hurt(game), 6.0);
    });
}
