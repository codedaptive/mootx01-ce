use queuekit::Job;

use super::named_job;

pub fn tagged_stream_job(stream: &str, tag: &str) -> Job {
    named_job(stream, &uuid::Uuid::new_v4().to_string(), 1, tag.as_bytes())
}
