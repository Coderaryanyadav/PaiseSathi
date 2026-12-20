//! Offline voice interaction state machine (FR-38).
//!
//! Workflow:
//!   Speak → RecognizeLocally → UserConfirmsTranscript → ExecuteQuery → DisplayAnswer → ReadAloud.
//!
//! Typing always remains available. Concrete offline STT/TTS engine selection
//! (whisper.cpp vs Vosk) is deferred per ADR-010.

use crate::{answer_question, QueryAnswer, QueryContext};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceStage {
    Idle,
    AwaitingTranscriptConfirmation { transcript: String },
    Answered { transcript: String, answer_text: String },
}

pub trait OfflineSpeechRecognizer {
    fn transcribe_pcm_offline(&self, audio_pcm: &[i16], lang_code: &str) -> Result<String, String>;
}

pub fn begin_confirmation(transcript: String) -> VoiceStage {
    VoiceStage::AwaitingTranscriptConfirmation { transcript }
}

pub fn confirm_and_answer(transcript: &str, ctx: &QueryContext<'_>) -> (VoiceStage, QueryAnswer) {
    let ans = answer_question(transcript, ctx);
    (
        VoiceStage::Answered {
            transcript: transcript.to_string(),
            answer_text: ans.read_aloud_text.clone(),
        },
        ans,
    )
}
