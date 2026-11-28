// 개발용 도구 — OBJ 파일들을 정면/비스듬히 두 시점에서 그려 PNG 로 저장한다(단색 회색, 면 음영만).
// 사용법: cargo run --example obj_preview -- <PNG 폴더> <obj 경로>...   (모델은 바닥 가운데가 원점, 높이 약 1 이라고 본다)

use std::rc::Rc;

use crackhead::render::mesh3d::{parse_obj_mtl, Camera, Mesh3D, MeshObject};
use miniquad::*;

struct Stage {
    ctx: Box<dyn RenderingBackend>,
    out: String,
    files: Vec<String>,
    done: bool,
}

impl EventHandler for Stage {
    fn update(&mut self) {}

    fn draw(&mut self) {
        if self.done {
            window::order_quit();
            return;
        }
        self.done = true;
        let mut mesh = Mesh3D::new(self.ctx.as_mut(), 480, 480);
        for (n, file) in self.files.iter().enumerate() {
            let text = std::fs::read_to_string(file).expect("obj 를 못 읽음");
            let data = Rc::new(parse_obj_mtl(&text, "").expect("obj 해석 실패"));
            let obj = MeshObject { center: [0.0; 3], yaw: 0.0, pitch: 0.0, roll: 0.0, scale: [1.0; 3], color: [0.75, 0.75, 0.75, 1.0], texture: None, walkable: false, solid: false, mesh: data };
            let quarter = std::f32::consts::FRAC_PI_4;
            let half = std::f32::consts::FRAC_PI_2;
            let views = [("front", [0.0, 0.6, 2.4], 0.0, -0.1), ("right", [2.4, 0.6, 0.0], half, -0.1), ("back", [0.0, 0.6, -2.4], std::f32::consts::PI, -0.1), ("left", [-2.4, 0.6, 0.0], -half, -0.1), ("tq", [1.7, 1.1, 1.7], quarter, -0.35)];
            for (tag, pos, yaw, pitch) in views {
                let cam = Camera { pos, yaw, pitch };
                mesh.render_ex(self.ctx.as_mut(), [0.2, 0.2, 0.22, 1.0], &cam, &[], std::slice::from_ref(&obj), std::f32::consts::PI / 3.0);
                let mut buf = vec![0u8; 480 * 480 * 4];
                self.ctx.texture_read_pixels(mesh.color_texture(), &mut buf);
                let mut img = image::RgbaImage::new(480, 480);
                for y in 0..480u32 {
                    for x in 0..480u32 {
                        let i = (((479 - y) * 480 + x) * 4) as usize;
                        img.put_pixel(x, y, image::Rgba([buf[i], buf[i + 1], buf[i + 2], 255]));
                    }
                }
                img.save(format!("{}/m{}_{}.png", self.out, n + 1, tag)).unwrap();
            }
        }
        println!("saved {} models", self.files.len());
        window::order_quit();
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("저장 폴더가 필요하다");
    let files: Vec<String> = args.collect();
    let conf = conf::Conf { window_title: "obj_preview".into(), window_width: 320, window_height: 240, ..Default::default() };
    miniquad::start(conf, move || Box::new(Stage { ctx: window::new_rendering_backend(), out, files, done: false }));
}
