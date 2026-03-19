use std::io;

use codex_protocol::ThreadId;
use codex_protocol::protocol::RolloutItem;
use codex_protocol::protocol::RolloutLine;
use codex_protocol::protocol::SessionMetaLine;
use time::OffsetDateTime;

use super::policy::is_persisted_response_item;
use super::recorder::RolloutRecorderParams;
use super::recorder::build_session_meta;
use super::recorder::format_rollout_timestamp;
use super::recorder::sanitize_rollout_item_for_persistence;
use crate::config::Config;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackRolloutAttachment {
    pub filename: String,
    pub contents: Vec<u8>,
}

pub fn feedback_rollout_attachment_filename(thread_id: ThreadId) -> String {
    format!("rollout-{thread_id}.jsonl")
}

pub(crate) struct EphemeralRolloutBuffer {
    attachment_filename: String,
    lines: Vec<RolloutLine>,
    event_persistence_mode: super::policy::EventPersistenceMode,
}

pub(crate) fn build_ephemeral_rollout_buffer(
    config: &Config,
    params: &RolloutRecorderParams,
) -> io::Result<Option<EphemeralRolloutBuffer>> {
    let RolloutRecorderParams::Create {
        conversation_id,
        forked_from_id,
        source,
        base_instructions,
        dynamic_tools,
        event_persistence_mode,
    } = params
    else {
        return Ok(None);
    };

    let session_meta = build_session_meta(
        config,
        *conversation_id,
        OffsetDateTime::now_utc(),
        *forked_from_id,
        source,
        base_instructions,
        dynamic_tools,
    )?;

    Ok(Some(EphemeralRolloutBuffer::new(
        feedback_rollout_attachment_filename(*conversation_id),
        session_meta,
        *event_persistence_mode,
    )))
}

impl EphemeralRolloutBuffer {
    fn new(
        attachment_filename: String,
        session_meta: codex_protocol::protocol::SessionMeta,
        event_persistence_mode: super::policy::EventPersistenceMode,
    ) -> Self {
        Self {
            attachment_filename,
            lines: vec![RolloutLine {
                timestamp: session_meta.timestamp.clone(),
                item: RolloutItem::SessionMeta(SessionMetaLine {
                    meta: session_meta,
                    git: None,
                }),
            }],
            event_persistence_mode,
        }
    }

    pub(crate) fn record_items(&mut self, items: &[RolloutItem]) -> io::Result<()> {
        let timestamp = format_rollout_timestamp(OffsetDateTime::now_utc())?;
        for item in items {
            if is_persisted_response_item(item, self.event_persistence_mode) {
                self.lines.push(RolloutLine {
                    timestamp: timestamp.clone(),
                    item: sanitize_rollout_item_for_persistence(
                        item.clone(),
                        self.event_persistence_mode,
                    ),
                });
            }
        }
        Ok(())
    }

    pub(crate) fn feedback_attachment(&self) -> io::Result<FeedbackRolloutAttachment> {
        let mut contents = Vec::new();
        for line in &self.lines {
            serde_json::to_writer(&mut contents, line)?;
            contents.push(b'\n');
        }
        Ok(FeedbackRolloutAttachment {
            filename: self.attachment_filename.clone(),
            contents,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codex_protocol::protocol::RolloutItem;
    use pretty_assertions::assert_eq;

    #[test]
    fn feedback_rollout_attachment_filename_uses_thread_id() {
        let thread_id = ThreadId::from_string("00000000-0000-0000-0000-000000000123")
            .expect("thread id should parse");
        assert_eq!(
            feedback_rollout_attachment_filename(thread_id),
            "rollout-00000000-0000-0000-0000-000000000123.jsonl"
        );
    }

    #[test]
    fn ephemeral_rollout_buffer_serializes_session_meta_and_persisted_items() {
        let session_meta = codex_protocol::protocol::SessionMeta {
            id: ThreadId::from_string("00000000-0000-0000-0000-000000000123")
                .expect("thread id should parse"),
            timestamp: "2026-03-19T10:11:12.000Z".to_string(),
            ..Default::default()
        };
        let mut buffer = EphemeralRolloutBuffer::new(
            "rollout-00000000-0000-0000-0000-000000000123.jsonl".to_string(),
            session_meta.clone(),
            super::super::policy::EventPersistenceMode::Extended,
        );
        let persisted_item = RolloutItem::Compacted(codex_protocol::protocol::CompactedItem {
            message: "compacted".to_string(),
            replacement_history: None,
        });
        buffer
            .record_items(std::slice::from_ref(&persisted_item))
            .expect("persisted items should serialize");

        let attachment = buffer
            .feedback_attachment()
            .expect("attachment should serialize");
        let contents = String::from_utf8(attachment.contents).expect("attachment should be utf8");
        let lines = contents.lines().collect::<Vec<_>>();
        assert_eq!(lines.len(), 2);

        let meta_line =
            serde_json::from_str::<serde_json::Value>(lines[0]).expect("session meta line");
        assert_eq!(meta_line["timestamp"], session_meta.timestamp);
        assert_eq!(meta_line["type"], "session_meta");
        assert_eq!(meta_line["payload"]["id"], session_meta.id.to_string());

        let persisted_line =
            serde_json::from_str::<serde_json::Value>(lines[1]).expect("persisted line");
        assert_eq!(persisted_line["type"], "compacted");
        assert_eq!(persisted_line["payload"]["message"], "compacted");
    }
}
