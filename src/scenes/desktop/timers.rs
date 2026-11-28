//! 시간에 따라 일어나는 일들 — 와이파이 상태 갱신, 첫 메일 도착,
//! 우측 하단 알림(토스트)의 수명, 그리고 OS 쪽 상태를 게임 창들에 알리는 신호(signals.rs).

use super::*;

impl DesktopScene {
    // 매 프레임 한 번 — 경과 시간(f.dt)만큼 각 타이머를 센다.
    pub(super) fn update_timers(&mut self, f: &mut Frame) {
        // 와이파이 상태는 매 프레임 물어보기엔 아까우니 몇 초마다 한 번만 갱신한다.
        const WIFI_CHECK_INTERVAL: f32 = 3.0;
        self.wifi_check_timer += f.dt;
        if self.wifi_check_timer >= WIFI_CHECK_INTERVAL {
            self.wifi_check_timer = 0.0;
            self.wifi_connected = network_connected();
        }

        // 게임 다운로드 파일이 첨부된 메일 도착 — 이미 도착했으면(불러온 저장에서도
        // true 로 남아있다) 더는 재지 않는다.
        if !self.fs.has_mail(MailId::Friend) {
            self.mail_timer += f.dt;
            if self.mail_timer >= MAIL_ARRIVAL_DELAY {
                self.deliver_mail(MailId::Friend, &f.settings);
            }
        }
        // 문(도어즈)의 편지 메일을 읽었는지 매 프레임 최신 값을 게임에 알려준다 — 문 게임이 일시
        // 정지에서 풀리는 조건이다(signals.rs).
        crate::signals::publish(crate::signals::OsState {
            letter_mail_read: self.fs.is_mail_read(MailId::Letter),
        });
        self.track_story_stage(f);
        if self.toast_timer > 0.0 {
            self.toast_timer -= f.dt;
            if self.toast_timer <= 0.0 {
                self.toast = None;
            }
        }
    }

    // 이야기 단계가 바뀔 때마다 이전 단계에서 얼마나 걸렸는지 로컬 플레이 기록에 남긴다(화면에는 아무것도 안 보인다).
    fn track_story_stage(&mut self, f: &mut Frame) {
        let stage = crate::foundation::story_stage(&self.fs);
        if stage != self.stage_clock.0 {
            // 막 켰을 때의 첫 프레임(1초 미만)은 건너뛴다.
            let (prev, secs) = self.stage_clock;
            if secs >= 1.0 {
                let enabled = f.settings.borrow().local_log;
                crate::foundation::playlog::event(enabled, "step", serde_json::json!({ "from": prev.index(), "to": stage.index(), "secs": secs.round() }));
            }
            self.stage_clock = (stage, 0.0);
            return;
        }
        self.stage_clock.1 += f.dt;
    }
}
