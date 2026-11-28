//! 메일 내용 — 메일 종류(MailId)마다 보낸 사람/제목/본문과, 받은편지함 목록으로 만드는 seed_messages.

use super::*;

// 첫 메일을 보낸 사람 — 도착 토스트(desktop.rs)에서도 같은 주소를 보여줘야 해서 공개.
pub const FIRST_MAIL_FROM: &str = "old.friend@mail.com";

// 두 번째 메일을 보낸 사람 — 이름이 깨져 있다(시트의 "깨져있는 이름의 이메일"). 폰트에
// 없는 글자(U+FFFD)는 렌더러가 깨진 글자(마름모) 자리표시자로 그려서 그대로 깨져 보인다.
pub const SECOND_MAIL_FROM: &str = "\u{FFFD}\u{FFFD}\u{FFFD}@mail.com";

// 메일마다 보낸 사람 — 첫 메일만 친구, 나머지는 이름이 깨져 있다. 알림 토스트(desktop.rs)도 쓴다.
pub fn mail_from(id: MailId, _lang: Language) -> &'static str {
    match id {
        MailId::Friend => FIRST_MAIL_FROM,
        _ => SECOND_MAIL_FROM,
    }
}

// 메일마다 제목(알림 토스트와 목록에 같은 걸 쓴다).
pub fn mail_subject(id: MailId, lang: Language) -> &'static str {
    t(
        lang,
        match id {
            MailId::Friend => s::GAME_MAIL_SUBJECT,
            MailId::Letter => s::LETTER_MAIL_SUBJECT,
            MailId::Outside => s::OUTSIDE_MAIL_SUBJECT,
            MailId::Shopping => s::SHOPPING_MAIL_SUBJECT,
            MailId::Meal => s::MEAL_MAIL_SUBJECT,
            MailId::End2F => s::END2F_MAIL_SUBJECT,
        },
    )
}

pub(super) fn mail_body(id: MailId, lang: Language) -> &'static str {
    t(
        lang,
        match id {
            MailId::Friend => s::GAME_MAIL_BODY,
            MailId::Letter => s::LETTER_MAIL_BODY,
            MailId::Outside => s::OUTSIDE_MAIL_BODY,
            MailId::Shopping => s::SHOPPING_MAIL_BODY,
            MailId::Meal => s::MEAL_MAIL_BODY,
            MailId::End2F => s::END2F_MAIL_BODY,
        },
    )
}

// 받은편지함의 메일들 — 도착한 순서대로(fs.mail_log). from/to 는 이메일 주소라 언어와 무관하게
// 그대로 두고 subject/body 는 지금 언어로 고른다. attachments 는 메시지와 같은 순서의 첨부
// (fs.mail_attachments() — apps/mod.rs::open() 이 구해 넘긴다).
pub(super) fn seed_messages(log: &[MailId], lang: Language, attachments: Vec<Option<(FileId, String, IconType)>>) -> Vec<MailMsg> {
    log.iter()
        .zip(attachments)
        .map(|(&id, attachment)| MailMsg {
            id,
            from: mail_from(id, lang),
            to: "you@mail.com",
            cc: "",
            subject: mail_subject(id, lang),
            body: mail_body(id, lang),
            attachment,
        })
        .collect()
}

impl MailMsg {
    // 언어가 바뀌었을 때 글(보낸 사람/제목/본문)만 새 언어로 다시 고른다.
    pub(super) fn relocalize(&mut self, lang: Language) {
        self.from = mail_from(self.id, lang);
        self.subject = mail_subject(self.id, lang);
        self.body = mail_body(self.id, lang);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_follow_a_language_change() {
        let mut msgs = seed_messages(&[MailId::Friend], Language::En, vec![None]);
        assert_eq!(msgs[0].subject, t(Language::En, s::GAME_MAIL_SUBJECT));
        msgs[0].relocalize(Language::Ko);
        assert_eq!(msgs[0].subject, t(Language::Ko, s::GAME_MAIL_SUBJECT));
        assert_eq!(msgs[0].body, t(Language::Ko, s::GAME_MAIL_BODY));
        msgs[0].relocalize(Language::Ja);
        assert_eq!(msgs[0].subject, t(Language::Ja, s::GAME_MAIL_SUBJECT));
    }
}
