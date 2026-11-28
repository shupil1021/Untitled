//! 코드로 만드는 에셋 — 메일로 오는 사진(꽃/충혈된 눈/금고 절반 …)과 효과음(WAV). 진짜 파일을 따로 두지 않고 시작할 때/쓸 때
//! 코드로 만들어낸다. (예전에는 설치하면 게임 안 File Explorer 에 `AppData\<게임>\` 가짜 폴더와 소스/설정/로그 파일이 생겼지만,
//! 그 "가짜 AppData 구조"는 없앴다. 이미지 목록의 앞 세 장(door/flower_pot/static)은 번호를 안 바꾸려고 그대로 남겨 뒀다.)

mod images;
mod sounds;

pub use images::{generated_images, FLOWER_IMAGE, FLOWER_IMAGE_NAME, REWARD_IMAGE_BASE};
pub use sounds::{flush_wav, quest_start_wav, sound_wav, wav_duration, SOUND_RATE};

// generated_images() 의 앞 세 장 이름 / sound_wav(i) 의 소리 이름 — 순서가 곧 번호다.
pub const IMAGE_NAMES: [&str; 3] = ["door.png", "flower_pot.png", "static.png"];
pub const SOUND_NAMES: [&str; 2] = ["ambience.wav", "door_creak.wav"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_sounds_are_valid_wav() {
        for i in 0..SOUND_NAMES.len() {
            let bytes = sound_wav(i);
            assert_eq!(&bytes[..4], b"RIFF");
            assert_eq!(&bytes[8..12], b"WAVE");
            let data_len = u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize;
            assert_eq!(bytes.len(), 44 + data_len);
            assert!(wav_duration(&bytes) > 1.0);
        }
    }
}
