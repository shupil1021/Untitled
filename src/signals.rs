//! OS(DesktopScene)가 창 안 게임에게 알려 주는 "지금 이런 상태다" 스냅숏 — 게임 앱은 FileSystem 을 직접
//! 못 보기 때문에(open() 이 만들 때 한 번 넘겨받는 값은 열려 있는 동안 안 바뀐다), OS 가 매 프레임 최신 값을
//! `publish` 로 써두고 게임이 `current` 로 읽는다. (마우스 시점 요청이 scenes::request_mouse_look 으로 반대
//! 방향으로 신호를 보내는 것과 같은 요령.)
//!
//! 일회성 이벤트 큐가 아니라 **상태 스냅숏**인 이유: 진실은 fs(저장되는 쪽)에 있고, 게임 창이 닫혀 있다가
//! 다시 열려도 "이미 메일을 읽었다"를 바로 알아야 한다(CRT SYS-2 중단 복구). 이벤트는 창이
//! 닫힌 사이에 사라지지만 상태는 매 프레임 다시 쓰이므로 놓치는 일이 없다. 새 신호가 필요하면 `OsState` 에 필드
//! 하나만 더하면 된다.

use std::sync::Mutex;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct OsState {
    /// 문(도어즈)의 편지 메일을 받은편지함에서 읽었다 — 문 게임에서 문이 달라지는 조건.
    pub letter_mail_read: bool,
}

static STATE: Mutex<OsState> = Mutex::new(OsState { letter_mail_read: false });

// 락이 독이 되어도(다른 스레드가 패닉) 값 자체는 멀쩡하므로 그대로 쓴다.
fn lock() -> std::sync::MutexGuard<'static, OsState> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// OS 쪽(desktop/timers.rs): 이번 프레임의 최신 상태로 통째로 덮어쓴다.
pub fn publish(state: OsState) {
    *lock() = state;
}

/// 게임 쪽: 가장 최근에 발행된 상태.
pub fn current() -> OsState {
    *lock()
}

/// 일부 필드만 바꾼다(테스트용 — 실제 게임에서는 OS 가 `publish` 로만 쓴다).
pub fn update(f: impl FnOnce(&mut OsState)) {
    f(&mut lock());
}
