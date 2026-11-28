//! 시작 방의 방/문/가구 — Blender 로 만든 OBJ 모델(assets/models, kim1e/3Doobject)을 불러와 책상/책장/우편함 자리에
//! 메시로 놓는다. 모델은 실행 파일에 같이 넣어서(include_str!) 파일 없이도 뜬다. 충돌은 모양 그대로가 아니라
//! 눈에 안 보이는 상자들(world::invisible_colliders)로 한다.

use std::cell::RefCell;
use std::rc::Rc;

use crate::render::mesh3d::{parse_obj_mtl, MeshData, MeshObject};

use super::world::{BED_ORIGIN, CHAIR_ORIGIN, CRATE_ORIGIN, DESK_ORIGIN, DRESSER_ORIGIN, MAILBOX_ORIGIN};

// 시작 방 모델 — Tripo 로 만든 로우폴리(assets/models/gray, 무채색). 모델은 높이가 대략 1 이 되게 정규화돼 있어서,
// 아래 크기표(미터)에 맞춰 축마다 따로 늘린다. 모델의 바닥 가운데가 원점이다.
// 문 모델이 서는 자리(문간 벽 가운데) — 문고리는 방 안쪽(+Z)을 본다. 모델 바닥이 바닥에서 살짝(0.024) 떠 있다.
const DOOR_ORIGIN: [f32; 3] = [0.0, 0.1 * 0.2375, -3.39];
// 문: 폭 1.57 x 높이 2.33 x 두께 0.12 (모델 0.486 x 1.0 x 0.256).
const DOOR_SCALE: [f32; 3] = [3.23, 2.33, 0.47];
// 책상: 길이 1.4(모델 z) x 깊이 0.72(모델 x) x 높이 0.8. 모델의 긴 변을 방의 가로(x)로 눕힌다.
const DESK_SCALE: [f32; 3] = [1.026, 1.22, 1.40];
// 책장: 깊이 0.46(모델 x) x 높이 1.85 x 폭 1.24(모델 z). 열린 면은 모델의 +x — 방 쪽(-x)을 보게 돌린다.
const BOOKCASE_SCALE: [f32; 3] = [1.24, 1.85, 2.0];
// 우편함: 전체 높이 1.22 — 모델이 비율 그대로 균일하게 커진다(기둥이 왼쪽(-x), 상자 문이 오른쪽(+x)).
const MAILBOX_SCALE: [f32; 3] = [1.235, 1.235, 1.235];
// 의자: 0.48 x 0.9 x 0.48. 모델의 앞은 +x(등받이가 -x) — 책상 쪽(+Z)을 보게 돌린다.
const CHAIR_SCALE: [f32; 3] = [0.954, 0.9, 1.055];
// 침대: 길이 1.9(모델 x) x 폭 1.0(모델 z) x 높이 0.9(머리판 포함). 머리판은 모델의 -x — 동쪽 벽 쪽(+x)이 되게 돌린다.
const BED_SCALE: [f32; 3] = [1.9, 1.35, 1.78];
// 나무 상자: 한 변 0.6.
const CRATE_SCALE: [f32; 3] = [0.6, 0.662, 0.6];
const WHITE: [f32; 4] = [1.0; 4];

// 정글 모델 — 멀리 보이는 언덕과 나무 한 그루(Blender 에서 방/문과 같은 단위로 만들었다).
const HILLS_SCALE: f32 = 0.2375; // (예전 방/문 모델과 같은 단위로 만든 언덕 모델의 배율)
pub const HILLS_ORIGIN: [f32; 3] = [0.0, -1.0, 68.0];
// 나무는 키 5m 쯤이 되게 키운다(모델은 8.7 높이).
const TREE_SCALE: f32 = 0.6;
pub const TREE_ORIGIN: [f32; 3] = [9.0, 0.0, 11.0];

thread_local! {
    static JUNGLE: RefCell<Option<[Rc<MeshData>; 2]>> = const { RefCell::new(None) };
    // 파싱은 한 번만 — 장면이 다시 만들어질 때마다 OBJ 를 또 읽지 않는다.
    static MODELS: RefCell<Option<[Rc<MeshData>; 7]>> = const { RefCell::new(None) };
}

fn load(obj: &str, mtl: &str) -> Rc<MeshData> {
    Rc::new(parse_obj_mtl(obj, mtl).expect("내장 모델 OBJ 가 잘못됨"))
}

// 순서: 책상, 책장, 우편함, 문, 의자, 침대, 상자.
fn models() -> [Rc<MeshData>; 7] {
    MODELS.with(|m| {
        m.borrow_mut()
            .get_or_insert_with(|| {
                [
                    load(include_str!("../../../assets/models/gray/desk.obj"), include_str!("../../../assets/models/gray/desk.mtl")),
                    load(include_str!("../../../assets/models/gray/bookcase.obj"), include_str!("../../../assets/models/gray/bookcase.mtl")),
                    load(include_str!("../../../assets/models/gray/mailbox.obj"), include_str!("../../../assets/models/gray/mailbox.mtl")),
                    load(include_str!("../../../assets/models/gray/door.obj"), include_str!("../../../assets/models/gray/door.mtl")),
                    load(include_str!("../../../assets/models/gray/chair.obj"), include_str!("../../../assets/models/gray/chair.mtl")),
                    load(include_str!("../../../assets/models/gray/bed.obj"), include_str!("../../../assets/models/gray/bed.mtl")),
                    load(include_str!("../../../assets/models/gray/crate.obj"), include_str!("../../../assets/models/gray/crate.mtl")),
                ]
            })
            .clone()
    })
}

fn object(mesh: &Rc<MeshData>, origin: [f32; 3], yaw: f32, scale: [f32; 3]) -> MeshObject {
    MeshObject { center: origin, yaw, pitch: 0.0, roll: 0.0, scale, color: WHITE, texture: None, walkable: false, solid: false, mesh: Rc::clone(mesh) }
}

// 정글 장면의 메시 — 언덕(먼 배경)과 나무. 나무 줄기 충돌은 floor2 가 눈에 안 보이는 상자로 따로 낸다.
pub fn jungle_meshes() -> Vec<MeshObject> {
    let [hills, tree] = JUNGLE.with(|m| {
        m.borrow_mut()
            .get_or_insert_with(|| {
                [
                    load(include_str!("../../../assets/models/jungle_hills.obj"), include_str!("../../../assets/models/jungle.mtl")),
                    load(include_str!("../../../assets/models/jungle_tree.obj"), include_str!("../../../assets/models/jungle.mtl")),
                ]
            })
            .clone()
    });
    vec![object(&hills, HILLS_ORIGIN, 0.0, [HILLS_SCALE; 3]), object(&tree, TREE_ORIGIN, 0.0, [TREE_SCALE; 3])]
}

// 문, 책상(안쪽 벽), 책장(동쪽 벽, 열린 면이 방 쪽), 우편함(서쪽 벽, 문이 방 쪽), 의자(책상 앞), 침대(북동쪽 모서리, 머리판이 동쪽 벽),
// 비스듬한 나무 상자. door_lift 는 문이 올라간 높이. 방 껍데기는 상자(world::room_walls_visible)로 그린다.
pub fn room_meshes(door_lift: f32) -> Vec<MeshObject> {
    let [desk, dresser, mailbox, door, chair, bed, crate_] = models();
    let door_at = [DOOR_ORIGIN[0], DOOR_ORIGIN[1] + door_lift, DOOR_ORIGIN[2]];
    let half = std::f32::consts::FRAC_PI_2;
    vec![
        object(&door, door_at, 0.0, DOOR_SCALE),
        object(&desk, DESK_ORIGIN, half, DESK_SCALE),
        object(&dresser, DRESSER_ORIGIN, std::f32::consts::PI, BOOKCASE_SCALE),
        object(&mailbox, MAILBOX_ORIGIN, 0.0, MAILBOX_SCALE),
        object(&chair, CHAIR_ORIGIN, -half, CHAIR_SCALE),
        object(&bed, BED_ORIGIN, std::f32::consts::PI, BED_SCALE),
        object(&crate_, CRATE_ORIGIN, 0.6, CRATE_SCALE),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_models_load_with_material_colors() {
        let meshes = room_meshes(0.0);
        assert_eq!(meshes.len(), 7);
        for m in &meshes {
            assert!(!m.mesh.triangles.is_empty());
            assert_eq!(m.mesh.tri_colors.len(), m.mesh.triangles.len());
        }
    }

    #[test]
    fn jungle_models_fit_the_vertex_budget() {
        let meshes = jungle_meshes();
        assert_eq!(meshes.len(), 2);
        // 렌더러는 한 번에 정점 65535 개까지만 그린다 — 박스(약 1.5만)가 들어갈 자리를 남긴다.
        let verts: usize = meshes.iter().map(|m| m.mesh.triangles.len() * 3).sum();
        assert!(verts <= 45_000, "{verts}");
    }
}
