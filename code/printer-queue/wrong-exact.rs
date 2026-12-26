use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        if job.pages >= per_turn {
            job.pages -= per_turn;
            jobs.push_back(job);
        } else {
            finished.push(job.name);
        }
    }
    finished
}
