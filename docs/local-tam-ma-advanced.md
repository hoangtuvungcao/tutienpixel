# Advanced Tâm Ma contract and local decisions

This implementation is grounded in the recovered public client, not a recovered private server. The public constants and wire fields below are preserved. Decisions not present in that client are identified as local match rules; they do not claim production-server parity.

## Source-backed contracts

`frontend/src/engine/05_world_maps_and_environment_art.js`, module 121, defines the public configuration. Module 122 defines the map coordinates, bridge cut cells and mirror regions. `frontend/src/engine/09_hud_and_modal_controllers.js`, module 535, contains the commands, accepted response fields and effects.

| Feature | Public command/state | Public constants applied |
| --- | --- | --- |
| Advanced mode | `tamma.caiDat {nangCao:boolean}`, state `cai.nangCao` | Defaults to false; room host changes settings in the lobby |
| Huyễn Hình | `tamma.huyen {mat}`, own `maKhi`, `huyen:{mat,het}`, `huyenSau`; `khoiMa` position effect | Unlock threshold 2, disguise 20,000 ms, cooldown 40,000 ms; attacking breaks disguise |
| Đoạn Kiều | `tamma.kiep {loai:"doan_kieu",cau}`, state `catCau`, `kiep.cau`, `tamma.giu {bat}` | Auto repair 25,000 ms; one-person hold 12,000 ms; endpoint radius 48 + 16 |
| Đục Thủy Kính | `tamma.kiep {loai:"duc_kinh"}`, `tamma.giu {bat}` | Auto clear 40,000 ms; clean at `lau_kinh` for 3,000 ms, radius 48 |
| Thủy Kính | `tamma.soi {bat}`, ack `vung`, own `soi`, `kinh {vung,duc,tat}`, public `gon` ripple flag | Use within 48; region centre/radius from the map; dots are `[x,y,mask]` |
| Chiêu Hồn | `tamma.chieuHon {}`, own `chieuHonDung`, `chieu {x,y}` effect | Ghost ability, 192-unit effect radius; client renders the effect for 5,000 ms |
| Tẩu Hỏa | Own `vai:"tau_hoa"`, final `thang:"tau_hoa"` | A real meeting vote sealing the neutral wins alone; being killed does not |
| Thắp Hương and long tasks | `cai.huong`, assigned `thap_huong`, `ganh_thuy`, own task `buoc` | Incense hold 2,600 ms; water hold 1,700 ms at each of `gieng`, `do_dan`, `do_vien`; bridge-winch task 3,600 ms |
| Linh Thuyền | `tamma.thuyen {}`, own `thuyen`, `thuyenSo`, `thuyenSau`; global `thuyen:{pha,ben,tu,den,bat,het}`; `dat {x,y,xuong:true}` | Map route and interpolation, docks for 6,000 ms, travels for 14,000 ms, boarding radius 56, public seat offsets |
| Kẹt Thuyền | `tamma.kiep {loai:"ket_thuyen"}` | Can start only during travel; freezes actual route progress for 15,000 ms, then completes the remaining travel time |
| Linh Khuyển | `cai.khuyen`, `khuyen {x,y,dir,tt}`, `sua {x,y}`, `tamma.banhBao {}`, own `banhBaoDung` | Sight 128, speed factor 0.8, chase 6,000 ms, bark interval 700 ms, hearing 320, food range 160, eating 30,000 ms |

The server validates membership, match phase, life, real room position and role before accepting these actions. Client-supplied charge counts, coordinates, timers and region lists do not grant authority. A disguise changes only a copied world snapshot's `name` and `cfg`; account identity, player ID, save and original appearance remain intact. Bridge cuts are map-supplied flattened tile indices, sanitized into coordinates and passed to the existing collision router so swept feet, bent paths and movement credit still apply.

Mirror packets go only to active users at the mirror. Clouded mirrors send empty region lists. Leaving the mirror stops the private feed. Advanced rooms run on a 300-ms activity cadence over the existing 100-ms transport heartbeat, keeping the public hound interpolation alive and matching the mirror update interval. Meetings, leave, match completion and lobby reset remove transient powers. Advanced mode has no currency, item or account reward of its own; the pre-existing completed-match quest flag remains a durable server result.

`caiHoTro` and `lenhHoTro` are local capability extensions so the frontend can accurately enable working settings and omit unsupported commands.

## Explicit local match rules

- Each verified fake Tông Vụ completed by a living Tâm Ma grants one Ma Khí, capped at 2. Two unlock repeated Huyễn Hình subject to cooldown; use does not spend the unlock. The public client exposes the threshold but does not contain the private accrual/consumption rules.
- Observed masks are recorded from living room participants within the public ordinary sight radii (Ma 224, student 176). This is a conservative distance book, not a claim to recover the private server's visibility/occlusion book. A Huyễn Hình target must be observed, alive, present and different from the actor.
- The 40-second Huyễn Hình cooldown begins when the server accepts the disguise. A valid attack attempt breaks it even when a shield absorbs the strike.
- Two opposite bridge endpoints held together use the existing one-second joint-hold rule. The public client supplies the one-person 12-second constant, but no separate two-person duration.
- Chiêu Hồn is one use per ghost per match. The public state exposes a used flag but no recovered server charge-allocation implementation.
- Mirror dots use the participant's current displayed mask, including a live disguise. Private-server reveal rules are unavailable. A visible hound is added to its actual mirror region; clouding also hides it.
- Every advanced match assigns exactly one shuffled non-Ma participant the neutral Tẩu Hỏa role. The public source contains no private probability or population threshold. The neutral gets fake tasks, no secondary role or personal talisman, and its tasks never contribute to student progress. It counts among living non-Ma for parity. Only an actual accepted meeting vote result can produce the solo win; clients cannot select roles or winners.
- Advanced task assignment adds a three-place Gánh Linh Thủy task. When `huong` is enabled, every ordinary student receives a proof task replacing one of the three short tasks. Ma and neutral players cannot receive the proof task. The public client does not expose a separate proof packet, so completing the server-timed, location-checked incense task emits the existing public `tin` message and records a match journal entry. Task allocation and proof delivery are explicit local policy.
- The ferry starts at dock A, uses server-owned route progress, and moves every passenger's transient world coordinates on the activity tick. Its passenger runtime marker blocks ordinary WebSocket movement. Ghosts may board because the public interaction has no living-only restriction. Passengers may kill/report at the normal verified ranges; all other land actions are blocked until disembarkation. Opposite land/boat states cannot attack each other. A corpse follows the ferry until its next dock, where it is placed on land. The ferry keeps its clock through meetings; meeting UI remains in control. Match completion returns remaining passengers to a real dock. No route coordinate enters an account save.
- A passenger disembarking voluntarily must wait 20 seconds before boarding again (one public dock+travel cycle). This bounded local cooldown is explicit because the public client only exposes `thuyenSau`, without the private duration.
- The hound patrols an explicit deterministic loop through public task points. It selects the nearest living present Ma within 128, chases for at most 6 seconds, then rests for 2 seconds before selecting again. Movement uses four-neighbour BFS over the public walkable ground, including active bridge cuts; no void, water or blocked cell is traversed. Speed is 0.8 × the public base 68 units/second with per-update elapsed time capped at 500 ms. Patrol, nearest-target choice and two-second rest are local AI policy because no private AI exists in the public source. Barks are sent only within 320 at intervals of at least 700 ms; targets and roles are not included in the hound wire packet.
- Each living Ma has one server-owned bánh bao per match. Feeding requires its real position within 160 and an enabled hound that is not already eating. The 30-second eating timer cannot be extended by forged fields, repeated commands or another food during the meal.

## Other public visual systems

- Public Huyết Nguyệt, Vân Triều, snow footsteps and wind-chime visuals are not advertised as completed advanced systems.

## Verification

Focused Rust tests cover settings, forged Huyễn Hình input, earned unlock, target validity, exact cooldown boundaries, expiry and lifecycle cleanup, actual bridge indices and repair timing, mirror privacy/clouding, ghost range/charge, unchanged canonical snapshots, private neutral assignment and real sealing, timed incense proof, all water-task locations, ferry seats/docks/pause/cooldown, and bounded hound chase/barks/food. DOM tests exercise actual public modules, including optional settings, ferry, food and sabotage capability controls. Root integration adds real world-snapshot restoration and routed bridge-collision regression coverage. A real WebSocket test boards the ferry through the public command, verifies forged walking is corrected, disembarks through the public command, and verifies ordinary movement resumes.
