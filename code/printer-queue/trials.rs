// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: the short job first
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(job) = jobs.pop_front() {
        if job.pages <= per_turn {
            finished.push(job.name);
        } else {
            jobs.push_back(Job { name: job.name, pages: job.pages - per_turn });
        }
    }
    finished
}

// === accept: while with is_empty
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = vec![];
    while !jobs.is_empty() {
        let mut job = jobs.pop_front().unwrap();
        if job.pages <= per_turn {
            finished.push(job.name);
            continue;
        }
        job.pages -= per_turn;
        jobs.push_back(job);
    }
    finished
}

// === accept: loop and match
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    loop {
        match jobs.pop_front() {
            None => return finished,
            Some(mut job) => {
                if job.pages > per_turn {
                    job.pages -= per_turn;
                    jobs.push_back(job);
                } else {
                    finished.push(job.name);
                }
            }
        }
    }
}

// === accept: a second queue for the next round
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    let mut round = jobs;
    while !round.is_empty() {
        let mut next = VecDeque::new();
        for mut job in round {
            if job.pages > per_turn {
                job.pages -= per_turn;
                next.push_back(job);
            } else {
                finished.push(job.name);
            }
        }
        round = next;
    }
    finished
}

// === accept: sorts by the number of rounds
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut list = Vec::new();
    for (i, job) in jobs.iter().enumerate() {
        list.push(((job.pages - 1) / per_turn, i, job.name.clone()));
    }
    list.sort();
    let mut names = Vec::new();
    for (_, _, name) in list {
        names.push(name);
    }
    names
}

// === accept: saturating_sub
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        job.pages = job.pages.saturating_sub(per_turn);
        if job.pages == 0 {
            finished.push(job.name);
        } else {
            jobs.push_back(job);
        }
    }
    finished
}

// === accept: min of both numbers
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        let printed = job.pages.min(per_turn);
        job.pages -= printed;
        if job.pages > 0 {
            jobs.push_back(job);
        } else {
            finished.push(job.name);
        }
    }
    finished
}

// === accept: a Vec and remove(0)
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut list = Vec::from(jobs);
    let mut finished = Vec::new();
    while !list.is_empty() {
        let mut job = list.remove(0);
        if job.pages > per_turn {
            job.pages -= per_turn;
            list.push(job);
        } else {
            finished.push(job.name);
        }
    }
    finished
}

// === accept: rotate the queue
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while !jobs.is_empty() {
        if jobs[0].pages > per_turn {
            jobs[0].pages -= per_turn;
            jobs.rotate_left(1);
        } else if let Some(job) = jobs.pop_front() {
            finished.push(job.name);
        }
    }
    finished
}

// === accept: page by page
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        let mut printed = 0;
        while printed < per_turn && job.pages > 0 {
            job.pages -= 1;
            printed += 1;
        }
        if job.pages == 0 {
            finished.push(job.name);
        } else {
            jobs.push_back(job);
        }
    }
    finished
}

// === accept: a tuple of the parts
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished: Vec<String> = Vec::with_capacity(jobs.len());
    while let Some(Job { name, pages }) = jobs.pop_front() {
        if pages > per_turn {
            jobs.push_back(Job { name, pages: pages - per_turn });
        } else {
            finished.push(name);
        }
    }
    finished
}

// === reject: an exact fit goes to the back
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

// === reject: in the order of the queue
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    for job in jobs {
        if per_turn > 0 {
            finished.push(job.name);
        }
    }
    finished
}

// === reject: sorted by pages
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut list = Vec::new();
    for job in jobs {
        list.push((job.pages.max(per_turn), job.name));
    }
    list.sort();
    let mut names = Vec::new();
    for (_, name) in list {
        names.push(name);
    }
    names
}

// === reject: the rest goes to the front
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        if job.pages > per_turn {
            job.pages -= per_turn;
            jobs.push_front(job);
        } else {
            finished.push(job.name);
        }
    }
    finished
}

// === reject: takes from the back
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_back() {
        if job.pages > per_turn {
            job.pages -= per_turn;
            jobs.push_front(job);
        } else {
            finished.push(job.name);
        }
    }
    finished
}

// === reject: the second turn prints everything
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    let mut rest = Vec::new();
    while let Some(job) = jobs.pop_front() {
        if job.pages > per_turn {
            rest.push(job.name);
        } else {
            finished.push(job.name);
        }
    }
    for name in rest {
        finished.push(name);
    }
    finished
}

// === reject: drops long jobs
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        if job.pages > per_turn {
            job.pages -= per_turn;
        } else {
            finished.push(job.name);
        }
    }
    finished
}

// === reject: each name once
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        if job.pages > per_turn {
            job.pages -= per_turn;
            jobs.push_back(job);
        } else {
            if !finished.contains(&job.name) {
                finished.push(job.name);
            }
        }
    }
    finished
}

// === reject: one page per turn
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        if job.pages > per_turn {
            job.pages -= 1;
            jobs.push_back(job);
        } else {
            finished.push(job.name);
        }
    }
    finished
}

// === reject: the last job in reverse
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        if job.pages > per_turn {
            job.pages -= per_turn;
            jobs.push_back(job);
        } else {
            finished.push(job.name);
        }
    }
    finished.reverse();
    finished
}

// === reject: lists a job in every turn
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        if job.pages > per_turn {
            job.pages -= per_turn;
            finished.push(job.name.clone());
            jobs.push_back(job);
        } else {
            finished.push(job.name);
        }
    }
    finished
}

// === reject: a new job for a rest of 1 is forgotten
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        if job.pages > per_turn {
            job.pages -= per_turn;
            if job.pages > 1 {
                jobs.push_back(job);
            }
        } else {
            finished.push(job.name);
        }
    }
    finished
}
