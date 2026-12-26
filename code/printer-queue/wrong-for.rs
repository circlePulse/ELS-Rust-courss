use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    for job in &mut jobs {
        if job.pages > per_turn {
            jobs.push_back(Job { name: job.name.clone(), pages: job.pages - per_turn });
        } else {
            finished.push(job.name.clone());
        }
    }
    finished
}
