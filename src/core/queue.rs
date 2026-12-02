//! The download queue as plain state: which job runs next, what an event does to a job.

use super::preset::Preset;
use super::ytdlp::{self, ErrorKind, Event};
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub type JobId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Queued,
    Reading,
    Downloading,
    Converting,
    Paused,
    Done,
    AlreadyHad,
    WaitingNetwork,
    /// yt-dlp failed; asking an embed mirror for a direct link.
    TryingMirror(ErrorKind),
    Failed(ErrorKind),
}

impl Status {
    pub fn is_running(self) -> bool {
        matches!(self, Self::Reading | Self::Downloading | Self::Converting | Self::TryingMirror(_))
    }
}

#[derive(Debug, Clone)]
pub struct Job {
    pub id: JobId,
    pub url: String,
    pub preset: Preset,
    pub title: Option<String>,
    pub site: Option<String>,
    pub size: Option<u64>,
    pub done: u64,
    pub total: Option<u64>,
    pub speed: Option<f64>,
    pub eta: Option<u64>,
    pub status: Status,
    pub error: Option<String>,
    pub file: Option<PathBuf>,
    pub destination: Option<PathBuf>,
    /// Mirror the file came from, e.g. "fxtwitter".
    pub via: Option<String>,
    /// Whether this run may pass browser cookies (set when retrying a login error).
    pub use_cookies: bool,
    /// Overwrite an existing file ("Baixar de novo").
    pub force: bool,
    /// Folder under the destination, e.g. the playlist's name.
    pub subdir: Option<String>,
    /// Direct media link from a mirror; downloaded instead of `url`.
    pub media: Option<String>,
    pub mirror_tried: bool,
    pub log: Vec<String>,
    last_progress: Instant,
}

const LOG_LINES: usize = 200;
pub const STALL_AFTER: Duration = Duration::from_secs(10);

impl Job {
    pub fn display_title(&self) -> &str {
        self.title.as_deref().unwrap_or(&self.url)
    }

    pub fn fraction(&self) -> Option<f32> {
        match self.status {
            Status::Done | Status::AlreadyHad => Some(1.0),
            _ => self.total.filter(|t| *t > 0).map(|t| (self.done as f32 / t as f32).min(1.0)),
        }
    }

    pub fn stalled(&self, now: Instant) -> bool {
        self.status == Status::Downloading && now.duration_since(self.last_progress) >= STALL_AFTER
    }

    fn reset_run(&mut self) {
        self.error = None;
        self.speed = None;
        self.eta = None;
        self.last_progress = Instant::now();
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub active: usize,
    pub done: usize,
    pub queued: usize,
    pub paused: usize,
    pub failed: usize,
    pub waiting_network: usize,
}

impl Counts {
    /// Closing now would lose work: something is downloading or waiting its turn.
    pub fn busy(&self) -> bool {
        self.active + self.queued > 0
    }
}

#[derive(Default)]
pub struct Queue {
    pub jobs: Vec<Job>,
    next_id: JobId,
}

impl Queue {
    pub fn add(&mut self, url: &str, preset: &Preset) -> JobId {
        self.add_in(url, preset, None)
    }

    pub fn add_in(&mut self, url: &str, preset: &Preset, subdir: Option<&str>) -> JobId {
        self.next_id += 1;
        self.jobs.push(Job {
            id: self.next_id,
            url: url.trim().to_string(),
            preset: preset.clone(),
            title: None,
            site: None,
            size: None,
            done: 0,
            total: None,
            speed: None,
            eta: None,
            status: Status::Queued,
            error: None,
            file: None,
            destination: None,
            via: None,
            use_cookies: false,
            force: false,
            subdir: subdir.map(String::from),
            media: None,
            mirror_tried: false,
            log: Vec::new(),
            last_progress: Instant::now(),
        });
        self.next_id
    }

    pub fn get(&self, id: JobId) -> Option<&Job> {
        self.jobs.iter().find(|j| j.id == id)
    }

    pub fn get_mut(&mut self, id: JobId) -> Option<&mut Job> {
        self.jobs.iter_mut().find(|j| j.id == id)
    }

    /// Jobs to start now, in queue order, marked as `Reading`.
    pub fn start_next(&mut self, concurrency: usize) -> Vec<JobId> {
        let running = self.jobs.iter().filter(|j| j.status.is_running()).count();
        let free = concurrency.saturating_sub(running);
        let mut started = Vec::new();
        for j in self.jobs.iter_mut().filter(|j| j.status == Status::Queued).take(free) {
            j.status = Status::Reading;
            j.reset_run();
            started.push(j.id);
        }
        started
    }

    pub fn log_line(&mut self, id: JobId, line: &str) {
        let Some(j) = self.get_mut(id) else { return };
        if j.log.len() == LOG_LINES {
            j.log.remove(0);
        }
        j.log.push(line.to_string());
        if let Some(ev) = ytdlp::parse_line(line) {
            apply(j, ev);
        }
    }

    /// The process ended. A run that never reported an error but exited non-zero still fails.
    pub fn finish(&mut self, id: JobId, success: bool) {
        let Some(j) = self.get_mut(id) else { return };
        if !j.status.is_running() {
            return;
        }
        j.speed = None;
        j.eta = None;
        if success && j.error.is_none() {
            if j.status != Status::AlreadyHad {
                j.status = Status::Done;
            }
            return;
        }
        let msg = j.error.get_or_insert_with(|| "ERROR: o yt-dlp terminou sem concluir".into());
        j.status = match ytdlp::classify(msg) {
            ErrorKind::Network => Status::WaitingNetwork,
            k => Status::Failed(k),
        };
    }

    /// Failed jobs a mirror may rescue, marked `TryingMirror`. Each job gets one mirror attempt per run.
    pub fn take_mirror_candidates(&mut self, eligible: impl Fn(&str) -> bool) -> Vec<JobId> {
        let mut ids = Vec::new();
        for j in &mut self.jobs {
            let Status::Failed(k) = j.status else { continue };
            let rescuable = matches!(k, ErrorKind::Login | ErrorKind::NoMedia | ErrorKind::Other);
            if rescuable && !j.mirror_tried && j.media.is_none() && eligible(&j.url) {
                j.mirror_tried = true;
                j.status = Status::TryingMirror(k);
                ids.push(j.id);
            }
        }
        ids
    }

    /// Outcome of a mirror lookup: queue the direct link, or fail with both reasons.
    pub fn mirror_result(&mut self, id: JobId, r: Result<(String, Option<String>, String), String>) {
        let Some(j) = self.get_mut(id) else { return };
        let Status::TryingMirror(k) = j.status else { return };
        match r {
            Ok((media, title, via)) => {
                j.media = Some(media);
                j.via = Some(via);
                if j.title.is_none() {
                    j.title = title;
                }
                j.status = Status::Queued;
                j.reset_run();
            }
            Err(e) => {
                j.status = Status::Failed(k);
                let orig = j.error.take().unwrap_or_default();
                j.error = Some(format!("{orig}\nEspelho: {e}"));
            }
        }
    }

    pub fn pause(&mut self, id: JobId) {
        if let Some(j) = self.get_mut(id).filter(|j| j.status.is_running() || j.status == Status::Queued) {
            j.status = Status::Paused;
            j.speed = None;
            j.eta = None;
        }
    }

    /// Back to the queue: resume a pause, retry a failure, or download a skipped file again.
    pub fn requeue(&mut self, id: JobId) {
        if let Some(j) = self.get_mut(id).filter(|j| !j.status.is_running()) {
            j.status = Status::Queued;
            j.mirror_tried = false;
            j.reset_run();
        }
    }

    pub fn requeue_network(&mut self) {
        let ids: Vec<_> = self.jobs.iter().filter(|j| j.status == Status::WaitingNetwork).map(|j| j.id).collect();
        ids.into_iter().for_each(|id| self.requeue(id));
    }

    pub fn remove(&mut self, id: JobId) -> Option<Job> {
        let i = self.jobs.iter().position(|j| j.id == id)?;
        Some(self.jobs.remove(i))
    }

    pub fn clear_finished(&mut self) {
        self.jobs.retain(|j| !matches!(j.status, Status::Done | Status::AlreadyHad));
    }

    pub fn counts(&self) -> Counts {
        let mut c = Counts::default();
        for j in &self.jobs {
            match j.status {
                s if s.is_running() => c.active += 1,
                Status::Done | Status::AlreadyHad => c.done += 1,
                Status::Queued => c.queued += 1,
                Status::Paused => c.paused += 1,
                Status::Failed(_) => c.failed += 1,
                Status::WaitingNetwork => c.waiting_network += 1,
                _ => {}
            }
        }
        c
    }

    /// Bytes done / bytes known, across jobs that know their size.
    pub fn overall(&self) -> (u64, u64) {
        self.jobs
            .iter()
            .filter(|j| !matches!(j.status, Status::Failed(_)))
            .filter_map(|j| {
                let total = j.total.or(j.size)?;
                let done = if j.fraction() == Some(1.0) { total } else { j.done.min(total) };
                Some((done, total))
            })
            .fold((0, 0), |(d, t), (a, b)| (d + a, t + b))
    }

    pub fn speed(&self) -> f64 {
        self.jobs.iter().filter(|j| j.status == Status::Downloading).filter_map(|j| j.speed).sum()
    }
}

fn apply(j: &mut Job, ev: Event) {
    match ev {
        Event::Meta { site, size, title } => {
            j.site = Some(site);
            j.size = size;
            j.title = Some(title);
            if j.status == Status::Reading {
                j.status = Status::Downloading;
            }
        }
        Event::Progress { done, total, speed, eta } => {
            if done != j.done || speed.is_some_and(|s| s > 0.0) {
                j.last_progress = Instant::now();
            }
            j.done = done;
            j.total = total.or(j.total);
            j.speed = speed;
            j.eta = eta;
            j.status = Status::Downloading;
        }
        Event::Converting => {
            j.status = Status::Converting;
            j.speed = None;
            j.eta = None;
        }
        Event::AlreadyDownloaded => j.status = Status::AlreadyHad,
        Event::Destination(p) => j.destination = Some(p),
        Event::File(p) => {
            // Progress totals are per stream (video, then audio); the merged file is the real size.
            if let Ok(m) = std::fs::metadata(&p) {
                j.total = Some(m.len());
                j.done = m.len();
            }
            j.file = Some(p);
        }
        Event::Error(msg) => j.error = Some(msg),
        Event::Outdated => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(n: usize) -> Queue {
        let mut q = Queue::default();
        let p = Preset::defaults().remove(0);
        for i in 0..n {
            q.add(&format!(" https://youtu.be/{i} "), &p);
        }
        q
    }

    #[test]
    fn starts_up_to_concurrency_in_order() {
        let mut q = q(5);
        assert_eq!(q.start_next(3), vec![1, 2, 3]);
        assert_eq!(q.start_next(3), Vec::<JobId>::new());
        q.finish(1, true);
        assert_eq!(q.start_next(3), vec![4]);
        assert_eq!(q.get(1).unwrap().status, Status::Done);
        assert_eq!(q.get(1).unwrap().url, "https://youtu.be/0");
    }

    #[test]
    fn events_drive_status() {
        let mut q = q(1);
        q.start_next(1);
        q.log_line(1, "META|Youtube|1000|Título");
        assert_eq!(q.get(1).unwrap().status, Status::Downloading);
        q.log_line(1, "DR|500|1000|NA|100.0|5");
        assert_eq!(q.get(1).unwrap().fraction(), Some(0.5));
        q.log_line(1, "[Merger] Merging formats");
        assert_eq!(q.get(1).unwrap().status, Status::Converting);
        q.log_line(1, "FILE|D:\\a.mp4");
        q.finish(1, true);
        let j = q.get(1).unwrap();
        assert_eq!(j.status, Status::Done);
        assert_eq!(j.display_title(), "Título");
        assert_eq!(j.log.len(), 4);
    }

    #[test]
    fn failures_are_classified_and_network_waits() {
        let mut q = q(3);
        q.start_next(3);
        q.log_line(1, "ERROR: [Instagram] 1: login required");
        q.finish(1, false);
        assert_eq!(q.get(1).unwrap().status, Status::Failed(ErrorKind::Login));
        q.log_line(2, "ERROR: Unable to download webpage: getaddrinfo failed");
        q.finish(2, false);
        assert_eq!(q.get(2).unwrap().status, Status::WaitingNetwork);
        q.finish(3, false);
        assert_eq!(q.get(3).unwrap().status, Status::Failed(ErrorKind::Other));
        assert!(q.get(3).unwrap().error.is_some());

        q.requeue_network();
        assert_eq!(q.get(2).unwrap().status, Status::Queued);
        assert_eq!(q.get(2).unwrap().error, None);
    }

    #[test]
    fn mirror_rescue_flow() {
        let mut q = Queue::default();
        let p = Preset::defaults().remove(0);
        q.add("https://x.com/a/status/1", &p);
        q.add("https://youtube.com/watch?v=1", &p);
        q.add("https://x.com/a/status/2", &p);
        q.start_next(3);
        for id in 1..=3 {
            q.log_line(id, "ERROR: [twitter] No video could be found in this tweet");
            q.finish(id, false);
        }
        let ids = q.take_mirror_candidates(|u| u.contains("x.com"));
        assert_eq!(ids, vec![1, 3]);
        assert!(q.take_mirror_candidates(|_| true).contains(&2), "only untried jobs");
        assert!(!q.take_mirror_candidates(|_| true).contains(&1));

        q.mirror_result(1, Ok(("https://v/1.mp4".into(), Some("@a · 1".into()), "fxtwitter".into())));
        let j = q.get(1).unwrap();
        assert_eq!(
            (j.status, j.media.as_deref(), j.via.as_deref(), j.display_title()),
            (Status::Queued, Some("https://v/1.mp4"), Some("fxtwitter"), "@a · 1")
        );

        q.mirror_result(3, Err("fxtwitter: HTTP 404".into()));
        let j = q.get(3).unwrap();
        assert_eq!(j.status, Status::Failed(ErrorKind::NoMedia));
        assert!(j.error.as_deref().unwrap().ends_with("Espelho: fxtwitter: HTTP 404"));
    }

    #[test]
    fn final_file_sets_real_size() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("a.mp4");
        std::fs::write(&f, vec![0u8; 3000]).unwrap();
        let mut q = q(1);
        q.start_next(1);
        q.log_line(1, "DR|100|100|NA|NA|NA");
        q.log_line(1, &format!("FILE|{}", f.display()));
        assert_eq!(q.get(1).unwrap().total, Some(3000));
    }

    #[test]
    fn already_downloaded_stays_skipped() {
        let mut q = q(1);
        q.start_next(1);
        q.log_line(1, "[download] D:\\a.mp4 has already been downloaded");
        q.finish(1, true);
        assert_eq!(q.get(1).unwrap().status, Status::AlreadyHad);
        assert_eq!(q.get(1).unwrap().fraction(), Some(1.0));
    }

    #[test]
    fn pause_resume_and_counts() {
        let mut q = q(4);
        q.start_next(2);
        q.pause(1);
        q.finish(1, false);
        assert_eq!(q.get(1).unwrap().status, Status::Paused, "killing a paused job is not a failure");
        let c = q.counts();
        assert_eq!((c.active, c.paused, c.queued), (1, 1, 2));
        assert!(c.busy());
        assert!(!Counts { paused: 3, done: 2, failed: 1, ..Default::default() }.busy());
        q.requeue(1);
        assert_eq!(q.start_next(2), vec![1]);
        q.requeue(1);
        assert_eq!(q.get(1).unwrap().status, Status::Reading, "running jobs are not requeued");
    }

    #[test]
    fn overall_progress_and_clear() {
        let mut q = q(3);
        q.start_next(3);
        q.log_line(1, "DR|50|100|NA|NA|NA");
        q.log_line(2, "DR|0|NA|NA|NA|NA");
        q.log_line(3, "DR|100|100|NA|NA|NA");
        q.finish(3, true);
        assert_eq!(q.overall(), (150, 200));
        q.clear_finished();
        assert_eq!(q.jobs.len(), 2);
    }

    #[test]
    fn log_is_capped() {
        let mut q = q(1);
        for i in 0..LOG_LINES + 10 {
            q.log_line(1, &format!("line {i}"));
        }
        let log = &q.get(1).unwrap().log;
        assert_eq!(log.len(), LOG_LINES);
        assert_eq!(log[0], "line 10");
    }
}
