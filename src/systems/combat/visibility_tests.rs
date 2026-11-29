//! Exercise real cast, attack, and damage routes against native team vision.
use super::*;
use crate::state::test_support;
use tokio::sync::{mpsc, RwLock};

const ACTIVITY: &str = "svActivity";

struct Fixture {
    state: Arc<AppState>,
    room: Arc<RwLock<MapRoom>>,
    receivers: HashMap<String, mpsc::UnboundedReceiver<String>>,
    enemy: Option<String>,
}

fn drain(rx: &mut mpsc::UnboundedReceiver<String>) -> Vec<Value> {
    let mut packets = Vec::new();
    while let Ok(packet) = rx.try_recv() {
        packets.push(serde_json::from_str(&packet).unwrap());
    }
    packets
}

async fn fixture(native: bool) -> Fixture {
    let state = test_support::state();
    let map = if native { "tam_lo" } else { "thanh_truc_lam" };
    let room = state.get_or_create_room(map, 1);
    let mut receivers = HashMap::new();
    let now = AppState::now_ms();
    let mut enemy = None;
    {
        let mut room = room.write().await;
        if !native {
            let mut target = room
                .enemies
                .values()
                .next()
                .expect("public forest enemy")
                .clone();
            target.x = 430.0;
            target.y = 400.0;
            target.hp = 100_000.0;
            target.hp_max = 100_000.0;
            target.dead = false;
            target.is_boss = false;
            enemy = Some(target.id.clone());
            room.enemies.clear();
            room.enemies.insert(target.id.clone(), target);
        } else {
            room.enemies.clear();
        }
        let roster = json!([
            {"id":"caster","name":"Caster","side":0,"alive":true,"abandoned":false,"damage":0,"kills":0,"deaths":0},
            {"id":"ally","name":"Ally","side":0,"alive":true,"abandoned":false,"damage":0,"kills":0,"deaths":0},
            {"id":"victim","name":"Victim","side":1,"alive":true,"abandoned":false,"damage":0,"kills":0,"deaths":0},
            {"id":"observer","name":"Observer","side":1,"alive":true,"abandoned":false,"damage":0,"kills":0,"deaths":0}
        ]);
        for (id, x) in [
            ("caster", if native { 1_000.0 } else { 400.0 }),
            ("ally", if native { 1_020.0 } else { 420.0 }),
            ("victim", 200.0),
            ("observer", 220.0),
        ] {
            let mut p = test_support::player(&state);
            p.id = id.into();
            p.user_id = id.into();
            p.name = id.into();
            p.map_id = map.into();
            p.khu = room.khu;
            p.x = x;
            p.y = 400.0;
            p.hp = 1_000.0;
            p.hp_max = 1_000.0;
            p.bp = 0.0;
            p.bp_max = 0.0;
            p.mp = 10_000.0;
            p.mp_max = 10_000.0;
            p.sp = 10_000.0;
            p.sp_max = 10_000.0;
            p.atk = 100.0;
            p.skill_power = 100.0;
            p.save["realm"] = json!("truc_co_3");
            p.save["flags"]["dao"] = json!("doc");
            p.save["bag"] = json!({"van_doc_ho_lo":1});
            p.save["learnedSkills"] = json!(state.game_data["Skills_DEFS"]
                .as_object()
                .unwrap()
                .iter()
                .filter(|(_, d)| d["dao"] == "doc")
                .map(|(id, _)| id.clone())
                .collect::<Vec<_>>());
            if native {
                p.save[ACTIVITY] = json!({
                    "id":"visibility-native-tamlo","kind":"tamlo","nativeTamLo":true,
                    "human":true,"active":true,"phase":"battle","done":false,
                    "map":map,"khu":room.khu,"readyAt":now-1_000,"battleEnd":now+600_000,
                    "start":now-2_000,"end":now+600_000,"roster":roster,
                    "mobs":[],"spectator":false,"admitted":true,"revision":1
                });
            }
            let (tx, rx) = mpsc::unbounded_channel();
            p.tx = tx;
            receivers.insert(id.into(), rx);
            enroll_combat_player(&state, &p);
            room.players.insert(id.into(), p);
        }
    }
    Fixture {
        state,
        room,
        receivers,
        enemy,
    }
}

#[tokio::test]
async fn combat_privacy_ordinary_spell_and_basic_hit_reach_bystander() {
    let mut f = fixture(false).await;
    let enemy = f.enemy.as_ref().unwrap().clone();
    handle_skill(
        &f.state,
        &f.room,
        "caster",
        &json!({
            "skillId":"thuc_kim_trung_trieu","targetId":enemy
        }),
    )
    .await;
    handle_attack(&f.state, &f.room, "caster", &json!({"targetId":enemy})).await;
    let frames = drain(f.receivers.get_mut("observer").unwrap());
    let spell = frames
        .iter()
        .find(|p| p["op"] == "act" && p["k"] == "spell")
        .expect("visible cast");
    assert_eq!(spell["id"], "caster");
    assert_eq!(spell["s"], "thuc_kim_trung_trieu");
    assert_eq!(spell["t"], enemy);
    assert_eq!(spell["ax"].as_f64(), Some(430.0));
    assert_eq!(spell["ay"].as_f64(), Some(400.0));
    assert!(frames
        .iter()
        .any(|p| p["op"] == "act" && p["k"] == "attack"));
    assert!(frames
        .iter()
        .any(|p| p["op"] == "hit" && p["id"] == enemy && p["by"] == "caster"));
    assert!(f.room.read().await.enemies[&enemy].hp < 100_000.0);
}

#[tokio::test]
async fn combat_privacy_tamlo_hidden_caster_spell_coordinates_stay_private() {
    let mut f = fixture(true).await;
    {
        let room = f.room.read().await;
        assert!(!combat_actor_visible_to(
            Some(&f.state),
            &room,
            "observer",
            "caster",
            AppState::now_ms()
        ));
        assert!(combat_actor_visible_to(
            Some(&f.state),
            &room,
            "ally",
            "caster",
            AppState::now_ms()
        ));
    }
    handle_skill(
        &f.state,
        &f.room,
        "caster",
        &json!({"skillId":"van_doc_chuong_vu"}),
    )
    .await;
    let mine = drain(f.receivers.get_mut("caster").unwrap());
    let spell = mine
        .iter()
        .find(|p| p["op"] == "act" && p["k"] == "spell")
        .expect("cast actually admitted");
    assert_eq!(spell["s"], "van_doc_chuong_vu");
    assert_eq!(spell["ax"].as_f64(), Some(1_000.0));
    let allied = drain(f.receivers.get_mut("ally").unwrap());
    assert!(allied
        .iter()
        .any(|p| p["op"] == "act" && p["id"] == "caster"));
    let opposing = drain(f.receivers.get_mut("observer").unwrap());
    assert!(!opposing
        .iter()
        .any(|p| p["op"] == "act" && p["id"] == "caster"));
    assert!(!opposing.iter().any(|p| p["op"] == "fx"
        && (p["o"] == "caster" || p["id"] == "caster" || p["x"].as_f64() == Some(1_000.0))));
}

#[tokio::test]
async fn combat_privacy_tamlo_visible_caster_cannot_leak_hidden_target_reference() {
    let mut f = fixture(true).await;
    {
        let mut room = f.room.write().await;
        room.players.get_mut("caster").unwrap().x = 200.0;
        assert!(combat_actor_visible_to(
            Some(&f.state),
            &room,
            "observer",
            "caster",
            AppState::now_ms()
        ));
        assert!(!combat_actor_visible_to(
            Some(&f.state),
            &room,
            "observer",
            "ally",
            AppState::now_ms()
        ));
    }
    // A self cast may carry an unused client target reference. Even such a
    // reference must not disclose an otherwise hidden actor to a bystander.
    handle_skill(
        &f.state,
        &f.room,
        "caster",
        &json!({
            "skillId":"van_doc_chuong_vu","targetId":"ally"
        }),
    )
    .await;
    let mine = drain(f.receivers.get_mut("caster").unwrap());
    let spell = mine
        .iter()
        .find(|p| p["op"] == "act" && p["k"] == "spell")
        .expect("cast actually admitted");
    assert_eq!(spell["t"], "ally");
    assert_eq!(spell["ax"].as_f64(), Some(200.0));
    assert_eq!(spell["ay"].as_f64(), Some(400.0));
    assert!(!drain(f.receivers.get_mut("observer").unwrap())
        .iter()
        .any(|p| p["op"] == "act" && p["t"] == "ally"));
}

#[tokio::test]
async fn combat_privacy_hidden_damage_keeps_personal_hurt_vitals_without_attacker() {
    let mut f = fixture(true).await;
    let now = AppState::now_ms();
    let (dealt, hp, bp) = {
        let mut room = f.room.write().await;
        assert!(can_pvp(&f.state, &room, "caster", "victim", now));
        assert!(!combat_actor_visible_to(
            Some(&f.state),
            &room,
            "victim",
            "caster",
            now
        ));
        let dealt =
            damage_player_with_passives(&f.state, &mut room, "caster", "victim", 50.0, now, true);
        (dealt, room.players["victim"].hp, room.players["victim"].bp)
    };
    assert!(dealt > 0.0);
    let mine = drain(f.receivers.get_mut("victim").unwrap());
    let hurt = mine
        .iter()
        .find(|p| p["op"] == "hurt")
        .expect("victim still receives damage");
    assert!(hurt.get("byId").is_none_or(Value::is_null));
    assert_eq!(hurt["hp"].as_f64(), Some(hp.round()));
    assert_eq!(hurt["bp"].as_f64(), Some(bp.round()));
    assert_eq!(hurt["dmg"].as_f64(), Some(dealt.round()));
    assert!(!drain(f.receivers.get_mut("observer").unwrap())
        .iter()
        .any(|p| p["op"] == "hit" && p["by"] == "caster"));

    // Becoming visible restores ordinary hit and attacker attribution.
    {
        let mut room = f.room.write().await;
        room.players.get_mut("caster").unwrap().x = 300.0;
        assert!(combat_actor_visible_to(
            Some(&f.state),
            &room,
            "victim",
            "caster",
            now + 1
        ));
        assert!(
            damage_player_with_passives(
                &f.state,
                &mut room,
                "caster",
                "victim",
                20.0,
                now + 1,
                true
            ) > 0.0
        );
    }
    assert!(drain(f.receivers.get_mut("victim").unwrap())
        .iter()
        .any(|p| p["op"] == "hurt" && p["byId"] == "caster"));
    assert!(drain(f.receivers.get_mut("observer").unwrap())
        .iter()
        .any(|p| p["op"] == "hit" && p["by"] == "caster" && p["id"] == "victim"));
}
