use super::*;

#[test]
fn content_arrow_keeps_its_type_and_pickup_across_a_save() {
    use crate::arrows::Touch;
    use crate::items::ItemStack;
    crate::projectiles::register_test_types();
    let tag = summoned(
        "ruby:quarrel",
        &[("inGround", Tag::Byte(1)), ("pickup", Tag::Byte(1))],
    );
    let (p, _) = arrow_from_nbt(&tag, None, |_| None).unwrap();
    assert_eq!(p.entity_type(), "ruby:quarrel");
    assert!(throwable_from_nbt(&tag, None).is_none());
    let saved = arrow_to_nbt(&p, [2; 4], None, None, None).unwrap();
    assert_eq!(kind(&saved).as_deref(), Some("ruby:quarrel"));
    let (loaded, _) = arrow_from_nbt(&saved, None, |_| None).unwrap();
    assert_eq!(loaded.entity_type(), "ruby:quarrel");
    assert_eq!(
        loaded.arrow.unwrap().player_touch(false),
        Touch::Give(ItemStack::new("ruby:shaft", 1))
    );

    // The saved entity id wins over a pickup stack that happens to be mod ammo.
    let plain = summoned(
        "minecraft:arrow",
        &[("item", saved.get("item").unwrap().clone())],
    );
    assert_eq!(
        arrow_from_nbt(&plain, None, |_| None)
            .unwrap()
            .0
            .entity_type(),
        "minecraft:arrow"
    );
}

/// `AbstractArrow.setPickupItemStack`: `/item` can put any stack on the arrow, and an empty one
/// puts the type's own item back. The type stays the one it was fired or loaded as.
#[test]
fn content_arrow_emptied_by_a_command_holds_its_own_item_again() {
    use crate::items::ItemStack;
    crate::projectiles::register_test_types();
    let (mut p, _) = arrow_from_nbt(&summoned("ruby:quarrel", &[]), None, |_| None).unwrap();
    for (stack, held) in [
        (Some("minecraft:spectral_arrow"), "minecraft:spectral_arrow"),
        (None, "ruby:shaft"),
    ] {
        assert!(p.set_slot_item(stack.map(|id| ItemStack::new(id, 1)), |_| None));
        assert_eq!(&*p.slot_item().unwrap().item, held);
        assert_eq!(p.entity_type(), "ruby:quarrel");
        let saved = arrow_to_nbt(&p, [3; 4], None, None, None).unwrap();
        assert_eq!(kind(&saved).as_deref(), Some("ruby:quarrel"));
    }
}

#[test]
fn content_arrow_binding_does_not_hijack_other_shots_or_allow_throwing_ammo() {
    use crate::items::ItemStack;
    crate::projectiles::register_test_types();
    assert!(crate::projectiles::thrown_by_item("ruby:shaft").is_none());
    for (item, expected) in [
        ("ruby:shaft", "ruby:quarrel"),
        ("ruby:ambiguous", "minecraft:arrow"),
        ("ruby:unknown", "minecraft:arrow"),
        ("ruby:gem", "minecraft:arrow"),
        ("minecraft:arrow", "minecraft:arrow"),
        ("minecraft:spectral_arrow", "minecraft:spectral_arrow"),
    ] {
        let (mut p, _) = arrow_from_nbt(&summoned("minecraft:arrow", &[]), None, |_| None).unwrap();
        p.set_arrow_item(&ItemStack::new(item, 1));
        assert_eq!(p.entity_type(), expected, "{item}");
    }
}

#[test]
fn a_mod_thrown_type_saves_its_id_and_item_and_loads_back() {
    crate::projectiles::register_test_types();
    let bolt = crate::projectiles::thrown_type("ruby:bolt").unwrap();
    let mut p = Projectile::new(
        ProjectileKind::Thrown(bolt),
        Vec3::new(1.0, 80.0, 2.0),
        None,
    );
    p.velocity = Vec3::new(0.0, 0.5, 1.0);
    assert!(saved_with_chunk(&p));
    let tag = throwable_to_nbt(&p, [1; 4], None, None).unwrap();
    assert_eq!(super::kind(&tag).as_deref(), Some("ruby:bolt"));
    let item = tag.get("Item").and_then(item_from_nbt).unwrap();
    assert_eq!(&*item.item, "ruby:gem");
    let back = throwable_from_nbt(&tag, None).unwrap();
    assert_eq!((&back.kind, back.velocity), (&p.kind, p.velocity));
    // NoGravity comes back too, as for vanilla's (a summoned bolt that floats).
    p.no_gravity = true;
    let tag = throwable_to_nbt(&p, [1; 4], None, None).unwrap();
    assert!(throwable_from_nbt(&tag, None).unwrap().no_gravity);
    let raw = Tag::compound([
        ("NoAI", Tag::Byte(1)),
        ("PersistenceRequired", Tag::Byte(1)),
    ]);
    let saved = throwable_to_nbt(&p, [1; 4], None, Some(&raw)).unwrap();
    for key in ["NoAI", "PersistenceRequired"] {
        assert_eq!(saved.get(key), raw.get(key));
    }
    // a type no mod declares now is not a thrown kind.
    assert!(throwable_kind("gone:bolt").is_none());
}
fn summoned(id: &str, extra: &[(&str, Tag)]) -> Tag {
    let mut c = vec![
        ("id", Tag::String(id.into())),
        ("Pos", doubles(&[0.5, 110.0, 0.5])),
        ("Motion", doubles(&[0.0, 0.0, 0.0])),
    ];
    c.extend(extra.iter().cloned());
    Tag::compound(c)
}

/// Four summoned kinds had no loader and stayed inert (a spectral arrow,
/// a shulker bullet, a llama's spit and an experience bottle never fell).
#[test]
fn summoned_projectiles_of_every_kind_load_and_honour_no_gravity() {
    use crate::entity_rules::EntityRules;
    let flag = ("NoGravity", Tag::Byte(1));
    let arrow = arrow_from_nbt(&summoned("minecraft:spectral_arrow", &[]), None, |_| None)
        .unwrap()
        .0;
    assert!(arrow.is_spectral_arrow() && !arrow.no_gravity);
    let held = arrow_from_nbt(
        &summoned("minecraft:spectral_arrow", std::slice::from_ref(&flag)),
        None,
        |_| None,
    )
    .unwrap()
    .0;
    assert!(held.no_gravity);
    // ...and it is saved as the entity type it is.
    let saved = arrow_to_nbt(&arrow, [1; 4], None, None, None).unwrap();
    assert_eq!(kind(&saved).as_deref(), Some("minecraft:spectral_arrow"));
    let plain = arrow_from_nbt(&summoned("minecraft:arrow", &[]), None, |_| None)
        .unwrap()
        .0;
    let saved = arrow_to_nbt(&plain, [1; 4], None, None, None).unwrap();
    assert_eq!(kind(&saved).as_deref(), Some("minecraft:arrow"));

    for id in ["minecraft:llama_spit", "minecraft:shulker_bullet"] {
        let p = spit_or_bullet_from_nbt(&summoned(id, &[]), None, None).unwrap();
        assert_eq!(p.kind.id(), id);
        assert!(!p.no_gravity && p.position == Vec3::new(0.5, 110.0, 0.5));
        let held = spit_or_bullet_from_nbt(&summoned(id, std::slice::from_ref(&flag)), None, None)
            .unwrap();
        assert!(held.no_gravity);
    }
    assert!(spit_or_bullet_from_nbt(&summoned("minecraft:arrow", &[]), None, None).is_none());
    // a spit and a target-less bullet are saved and selectable (`/data`, `@e`).
    let spit = spit_or_bullet_from_nbt(&summoned("minecraft:llama_spit", &[]), None, None).unwrap();
    assert!(saved_with_chunk(&spit));
    let saved = spit_or_bullet_to_nbt(&spit, [1; 4], None, None, None).unwrap();
    assert_eq!(kind(&saved).as_deref(), Some("minecraft:llama_spit"));

    // A summoned experience bottle flies as the bottle item, with a bottle's gravity.
    let bottle = throwable_from_nbt(&summoned("minecraft:experience_bottle", &[]), None).unwrap();
    assert_eq!(bottle.kind.id(), "minecraft:experience_bottle");
    assert!(!bottle.no_gravity && (bottle.get_gravity() - 0.07).abs() < 1e-12);
    let held = throwable_from_nbt(&summoned("minecraft:experience_bottle", &[flag]), None).unwrap();
    assert!(held.no_gravity && held.get_gravity() == 0.0);
    let saved = throwable_to_nbt(&bottle, [1; 4], None, None).unwrap();
    assert_eq!(kind(&saved).as_deref(), Some("minecraft:experience_bottle"));
    let item = saved.get("Item").and_then(item_from_nbt).unwrap();
    assert_eq!(&*item.item, "minecraft:experience_bottle");
}

#[test]
fn no_gravity_survives_save_and_load_for_orbs() {
    // Entity.saveWithoutId / load: NoGravity round-trips on a kind that
    // fall by their own tick (orb, item, arrow, fireball).
    let mut orb = orbs_from_nbt(&Tag::compound([
        ("Pos", doubles(&[0.0, 10.0, 0.0])),
        ("NoGravity", Tag::Byte(1)),
    ]))
    .remove(0);
    assert!(orb.no_gravity);
    let back = orbs_from_nbt(&orb_to_nbt(&orb, [1; 4])).remove(0);
    assert!(back.no_gravity);
    orb.no_gravity = false;
    assert!(orb_to_nbt(&orb, [1; 4]).get("NoGravity").is_none());
}
