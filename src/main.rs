// PalaceOS — Windows 9x 풍 가짜 데스크톱 OS (miniquad).
//
// 실제 로직은 src/lib.rs 가 선언하는 라이브러리 크레이트(crackhead) 쪽에 다
// 있다 — src/bin/director.rs(연출/영상 제작용 컨트롤러)도 같은 라이브러리를
// 가져다 쓴다.

// 게임을 실행할 때 검은 콘솔창이 같이 뜨지 않게(Windows 전용 설정, 다른 OS 에서는 무시된다).
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::cell::RefCell;
use std::rc::Rc;

use miniquad::*;

use crackhead::render::crt::{viewport_4x3, warp, Crt};
use crackhead::foundation;
use crackhead::foundation::{Settings, FPS_OPTS, RES_OPTS};
use crackhead::render::gfx::{Assets, Renderer, VIRTUAL_H as VH, VIRTUAL_W as VW};
use crackhead::scenes::{lobby::LobbyScene, Frame, FrameClock, Input, SceneManager};
use crackhead::ui::draw_cursor;

// 가상 해상도. 씬/UI 는 항상 이 좌표계(640x480)에서 그린다.
// (오프스크린 렌더 해상도는 설정에 따라 달라지지만, 레이아웃 좌표는 항상 640x480)

struct Stage {
    ctx: Box<dyn RenderingBackend>,
    renderer: Renderer,
    crt: Crt,
    assets: Assets,
    scenes: SceneManager,
    input: Input,
    settings: Rc<RefCell<Settings>>,
    crt_res: usize,
    // 창 안 3D 게임이 마우스 시점 모드를 요청 중인지(scenes::request_mouse_look) —
    // 켜져 있는 동안은 실제 커서를 화면 가운데에 계속 되돌려 두고 움직인 양만
    // input.look_delta 에 쌓는다. look_skip 은 막 켜진 직후, 되돌리기 전에 이미
    // 큐에 들어와 있던 이동 이벤트 하나를 버리는 용도(안 그러면 시점이 한 번 확 튄다).
    mouse_look: bool,
    look_skip: bool,
    clock: FrameClock,
}

impl Stage {
    fn new() -> Stage {
        // 일부 PC(그래픽 드라이버 등)에서 OS 커서가 안 보이는 문제가 있어, OS 커서는 아예
        // 숨기고 항상 우리가 직접 그려서(draw_cursor) 확실히 보이게 한다.
        window::show_mouse(false);
        let mut ctx: Box<dyn RenderingBackend> = window::new_rendering_backend();
        let renderer = Renderer::new(ctx.as_mut());
        // 취향 설정(언어 등)은 palaceos_settings.json 에 즉시 저장되는 전용 파일이라
        // 그쪽을 최우선으로 쓰고, 그게 없으면(예: 이 기능 이전에 만들어진 예전
        // 저장 파일만 있는 경우) 게임 진행 저장 안에 같이 들어있던 settings 로,
        // 그것도 없으면 기본값으로 시작한다.
        let mut settings =
            foundation::load_settings().or_else(|| foundation::load().map(|s| s.settings)).unwrap_or_default();
        // 해상도/프레임레이트 옵션 목록 개수가 나중에 바뀔 수 있으므로, 예전에
        // 저장된 인덱스가 지금은 범위를 벗어날 수 있다 — 그대로 쓰면 배열 밖
        // 인덱싱으로 패닉난다.
        if settings.res_idx >= RES_OPTS.len() {
            settings.res_idx = Settings::new().res_idx;
        }
        if settings.fps_idx >= FPS_OPTS.len() {
            settings.fps_idx = Settings::new().fps_idx;
        }
        if settings.bg_color_idx >= foundation::BG_COLORS.len() {
            settings.bg_color_idx = Settings::new().bg_color_idx;
        }
        let res_idx = settings.res_idx;
        let (_, w, h) = RES_OPTS[res_idx];
        let crt = Crt::new(ctx.as_mut(), w, h);
        let assets = Assets::load(ctx.as_mut());
        let scenes = SceneManager::new(Box::new(LobbyScene::new()));
        Stage {
            ctx,
            renderer,
            crt,
            assets,
            scenes,
            input: Input::default(),
            settings: Rc::new(RefCell::new(settings)),
            crt_res: res_idx,
            mouse_look: false,
            look_skip: false,
            clock: FrameClock::new(),
        }
    }

    // 실제 창 좌표 → 가상 해상도(640x480) 좌표.
    // CRT 셰이더가 배럴 왜곡을 적용하므로, 커서 아래 "보이는" 위치로 매핑하려면
    // 여기서도 똑같은 왜곡을 적용해야 한다 (안 그러면 가장자리에서 클릭 위치가 어긋난다).
    fn to_virtual(&self, x: f32, y: f32) -> (f32, f32) {
        let (sw, sh) = window::screen_size();
        let (ox, oy, vw, vh) = viewport_4x3(sw, sh);
        let uv = ((x - ox) / vw, (y - oy) / vh);
        let (wx, wy) = warp(uv.0, uv.1);
        (wx * VW as f32, wy * VH as f32)
    }
}

impl EventHandler for Stage {
    fn update(&mut self) {}

    fn draw(&mut self) {
        // 프레임 시간은 단조 시계로 잰다(FrameClock) — PC 시스템 시간을 돌려도 dt 가 튀지 않는다.
        // 프레임이 한 번 크게 끊기면(창 포커스 복귀, 첫 프레임, OS 가 잠깐 시간을
        // 안 준 경우 등) dt 가 순간적으로 아주 커질 수 있어서 500ms 로 상한을
        // 둔다 — 그래도 Backspace 꾹 누르기 반복 삭제처럼 "dt 누적치"를 그대로
        // 반복 횟수로 바꾸는 로직은 이 상한만으론 부족해서(500ms 도 반복
        // 간격보다 훨씬 크다) mail.rs 쪽에 따로 더 촘촘한 상한을 뒀다
        // (BACKSPACE_MAX_DT_PER_FRAME 참고).
        let (dt, elapsed) = self.clock.tick();

        // 설정 해상도가 바뀌면 오프스크린 렌더 타깃을 다시 만든다.
        let res_idx = self.settings.borrow().res_idx;
        if res_idx != self.crt_res {
            let (_, w, h) = RES_OPTS[res_idx];
            self.crt.set_resolution(self.ctx.as_mut(), w, h);
            self.crt_res = res_idx;
        }

        {
            let s = self.settings.borrow();
            crackhead::apps::set_game_language(s.language);
            crackhead::apps::set_game_keys(s.keys.resolved());
            crackhead::apps::set_game_text_scale(if s.large_text { 1.35 } else { 1.0 });
        }
        self.renderer.begin(VW as f32, VH as f32);
        let (quit, cursor, show_cursor) = {
            let mut frame = Frame {
                ctx: self.ctx.as_mut(),
                r: &mut self.renderer,
                assets: &self.assets,
                input: &self.input,
                settings: self.settings.clone(),
                dt,
                time: elapsed,
                cursor: crackhead::ui::CursorKind::Arrow,
                show_cursor: true,
            };
            let quit = self.scenes.update(&mut frame);
            (quit, frame.cursor, frame.show_cursor)
        };

        let want_look = crackhead::scenes::take_mouse_look_request();
        if want_look && !self.mouse_look {
            recenter_cursor();
            self.look_skip = true;
        }
        #[cfg(not(windows))]
        if want_look != self.mouse_look {
            window::set_cursor_grab(want_look);
        }
        self.mouse_look = want_look;
        let show_cursor = show_cursor && !self.mouse_look;

        // 씬 위에 커서를 맨 마지막으로 그려서 항상 모든 UI 위에 보이게 한다.
        // (부팅 화면처럼 마우스가 필요 없는 씬은 show_cursor 를 꺼서 아예 안 그린다.)
        if show_cursor {
            let cursor_scale = self.settings.borrow().cursor_scale;
            draw_cursor(&mut self.renderer, self.assets.cursor, cursor, self.input.mouse.0, self.input.mouse.1, cursor_scale);
        }

        self.crt.begin(self.ctx.as_mut());
        self.renderer.flush(self.ctx.as_mut());
        self.ctx.end_render_pass();

        let (ca_amount, crt_intensity) = {
            let s = self.settings.borrow();
            // 읽기 모드 — 색수차를 끄고 스캔라인/비네팅을 줄여 글자를 또렷하게 한다(곡률은 마우스 좌표와 묶여 그대로).
            if s.reading_mode { (0.0, s.crt_intensity.min(0.35)) } else { (s.chromatic_aberration, s.crt_intensity) }
        };
        self.crt.present(self.ctx.as_mut(), elapsed, ca_amount, crt_intensity);
        self.ctx.commit_frame();

        self.input.end_frame();

        // Settings 의 Frame rate 값을 실제로 적용 — miniquad 가 vsync 를 직접 노출하지
        // 않아서, 프레임에 남는 시간만큼 수동으로 재워서 목표 fps 를 맞춘다. 이게 없으면
        // 화면이 낼 수 있는 만큼 무제한으로 계속 그려서 GPU 점유율이 불필요하게 높아진다.
        let fps_idx = self.settings.borrow().fps_idx;
        let target_fps = FPS_OPTS.get(fps_idx).map_or(60, |(_, f)| *f);
        if target_fps > 0 {
            // 0 = "Unlimited" — 제한 없이 그대로 둔다.
            let target_dt = 1.0 / target_fps as f64;
            let frame_elapsed = self.clock.since_last_tick();
            if frame_elapsed < target_dt {
                std::thread::sleep(std::time::Duration::from_secs_f64(target_dt - frame_elapsed));
            }
        }

        if quit {
            // 열려있는 웹뷰가 있으면 여기서 멈추라는 신호를 보내고 실제로 다 끝날
            // 때까지 기다린 뒤 지운다 — Official Site 를 켜둔 채로 꺼도 확실히 지워진다.
            crackhead::platform::webview::shutdown_all_and_cleanup();
            window::order_quit();
        }
    }

    fn mouse_motion_event(&mut self, x: f32, y: f32) {
        #[cfg(not(windows))]
        if self.mouse_look {
            return; // 상대 이동량은 raw_mouse_motion 으로 받는다.
        }
        #[cfg(windows)]
        if self.mouse_look {
            // 마우스 시점 모드 — 가상 커서는 그 자리에 멈춰두고, 화면 가운데에서
            // 벗어난 만큼만 look_delta 로 넘긴 뒤 다시 가운데로 되돌린다.
            let (sw, sh) = window::screen_size();
            let (dx, dy) = (x - sw / 2.0, y - sh / 2.0);
            if dx.abs() < 0.01 && dy.abs() < 0.01 {
                return;
            }
            if self.look_skip {
                self.look_skip = false;
            } else {
                self.input.look_delta.0 += dx;
                self.input.look_delta.1 += dy;
            }
            recenter_cursor();
            return;
        }
        self.input.mouse = self.to_virtual(x, y);
    }

    #[cfg(not(windows))]
    fn raw_mouse_motion(&mut self, dx: f32, dy: f32) {
        if self.mouse_look {
            self.input.look_delta.0 += dx;
            self.input.look_delta.1 += dy;
        }
    }

    fn mouse_button_down_event(&mut self, button: MouseButton, x: f32, y: f32) {
        if button == MouseButton::Left {
            self.input.mouse = self.to_virtual(x, y);
            self.input.mouse_down = true;
            self.input.mouse_clicked = true;
        } else if button == MouseButton::Right {
            self.input.mouse = self.to_virtual(x, y);
            self.input.right_clicked = true;
        }
    }

    fn mouse_button_up_event(&mut self, button: MouseButton, _x: f32, _y: f32) {
        if button == MouseButton::Left {
            self.input.mouse_down = false;
        }
    }

    fn mouse_wheel_event(&mut self, _x: f32, y: f32) {
        self.input.wheel += y;
    }

    fn key_down_event(&mut self, keycode: KeyCode, _mods: KeyMods, repeat: bool) {
        self.input.on_key_down(keycode, repeat);
    }

    fn key_up_event(&mut self, keycode: KeyCode, _mods: KeyMods) {
        self.input.on_key_up(keycode);
    }

    fn char_event(&mut self, character: char, _mods: KeyMods, _repeat: bool) {
        self.input.on_char(character);
    }
}

// 실제 커서를 이 창의 클라이언트 영역 정가운데로 되돌린다 — miniquad 0.4 엔 커서
// 위치를 지정하는 API 가 없어서 Win32 를 직접 부른다(이 프로젝트는 Windows 전용).
#[cfg(windows)]
fn recenter_cursor() {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
    use windows::Win32::UI::WindowsAndMessaging::SetCursorPos;
    let (sw, sh) = window::screen_size();
    unsafe {
        let hwnd = GetActiveWindow();
        if hwnd.is_invalid() {
            return;
        }
        let mut pt = POINT { x: (sw / 2.0) as i32, y: (sh / 2.0) as i32 };
        if ClientToScreen(hwnd, &mut pt).as_bool() {
            let _ = SetCursorPos(pt.x, pt.y);
        }
    }
}

// Windows 가 아니면 커서를 직접 옮기지 않는다 — 대신 시점 모드 동안 커서를 창에 가두고
// (set_cursor_grab) raw_mouse_motion 의 상대 이동량을 쓴다.
#[cfg(not(windows))]
fn recenter_cursor() {}

fn main() {
    let conf = conf::Conf {
        window_title: "BlackOut".to_owned(),
        fullscreen: true,
        high_dpi: true,
        ..Default::default()
    };
    miniquad::start(conf, || Box::new(Stage::new()));
}
