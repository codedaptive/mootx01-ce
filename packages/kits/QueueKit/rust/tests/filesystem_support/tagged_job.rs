use queuekit::Job;

use super::tagged_stream_job;

pub fn tagged_job(tag: &str) -> Job {
    tagged_stream_job("encode", tag)
}
