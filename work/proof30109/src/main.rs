use horizon_client_lib::save::together::{EntityEdit, Together};
use horizon_client_lib::save::{LevelShape, SaveDir};
use horizon_core::nbt::Tag;
use std::{collections::HashMap, fs, path::Path};

fn snapshot(root: &Path, label: &str) {
    let path = root.join(label).join("entities");
    fs::create_dir_all(&path).unwrap();
    for file in fs::read_dir(root.join("world/entities")).unwrap() {
        let file = file.unwrap();
        if file.file_type().unwrap().is_file() {
            fs::copy(file.path(), path.join(file.file_name())).unwrap();
        }
    }
}

fn run(root: &Path, warm: bool) {
    fs::create_dir(&root).unwrap();
    let save = SaveDir::new(root.join("world"), LevelShape::OVERWORLD);
    let source = (0, 0);
    let dest = (32, 0);
    let item = |x: f64| {
        Tag::compound([
            ("id", Tag::String("minecraft:item".into())),
            ("UUID", Tag::IntArray(vec![1, 2, 3, 44])),
            (
                "Pos",
                Tag::List([x, 64., 0.5].map(|v| Tag::Double(v.to_bits())).to_vec()),
            ),
            (
                "Item",
                Tag::compound([
                    ("id", Tag::String("minecraft:diamond_sword".into())),
                    ("count", Tag::Int(1)),
                ]),
            ),
        ])
    };
    let cow = Tag::compound([
        ("id", Tag::String("minecraft:cow".into())),
        ("UUID", Tag::IntArray(vec![1, 2, 3, 45])),
    ]);
    save.save_entities(vec![(source, vec![item(0.5)])]).unwrap();
    snapshot(root, "before");
    if warm {
        assert!(save.try_load_entities(32, 0).unwrap().is_empty());
    }
    let blocked = save.root.join("entities/r.1.0.mca");
    fs::create_dir(&blocked).unwrap();
    let mut entities = HashMap::<_, EntityEdit>::new();
    entities
        .entry(source)
        .or_default()
        .remove
        .insert([1, 2, 3, 44]);
    entities.entry(dest).or_default().add.push(item(512.5));
    let (tell, done) = std::sync::mpsc::channel();
    save.save_together(
        Together {
            entities,
            apart: false,
            done: Some(Box::new(move |result| tell.send(result).unwrap())),
        },
        None,
    )
    .unwrap();
    let reason = done
        .recv_timeout(std::time::Duration::from_secs(30))
        .unwrap()
        .unwrap_err();
    println!("move refused (warm={warm}): {reason}");
    assert!(save.try_load_entities(0, 0).unwrap().is_empty());
    snapshot(root, "after-move");
    assert!(
        save.save_entities(vec![(source, vec![cow]), (dest, vec![item(512.5)])])
            .is_err()
    );
    snapshot(root, "blocked");
    save.write_refused(true).unwrap();
    assert!(save.flush().is_err());
    snapshot(root, "blocked-again");
    fs::remove_dir(&blocked).unwrap();
    save.write_refused(true).unwrap();
    assert!(save.flush().is_err());
    assert!(!save.owes_records());
    save.ensure_durable().unwrap();
    snapshot(root, "retried");
}

fn main() {
    let root = std::env::current_dir()
        .unwrap()
        .join(format!("proof-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    run(&root.join("cold"), false);
    run(&root.join("warm"), true);
    println!("SNAPSHOTS={}", root.display());
}
