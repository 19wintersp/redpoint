use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Result, Error};
use tokio::sync::mpsc::{
	self, UnboundedReceiver as Receiver, UnboundedSender as Sender,
};
use tokio_cron_scheduler::{Job, JobScheduler};
use uuid::Uuid;

const DELAY: u64 = 5;

pub type JobResult<E = Error> = Option<Result<(), E>>;

struct JobMessage {
	job: Uuid,
	result: JobResult,
}

pub struct Worker {
	scheduler: JobScheduler,
	manager: Mutex<Manager>,
	result_tx: Sender<JobMessage>,
}

impl Worker {
	pub async fn new() -> Result<Self> {
		let scheduler = JobScheduler::new().await?;
		scheduler.start().await?;

		let (result_tx, result_rx) = mpsc::unbounded_channel();

		Ok(Self {
			scheduler,
			manager: Mutex::new(Manager {
				result_rx,
				results: HashMap::new(),
			}),
			result_tx,
		})
	}

	pub fn job_result(&self, job: &Uuid) -> Option<JobResult<()>> {
		self.manager.lock().unwrap().job_result(job)
	}

	pub fn take_job_result(&self, job: &Uuid) -> Option<JobResult> {
		self.manager.lock().unwrap().take_job_result(job)
	}

	pub async fn run(
		&self,
		task: impl Future<Output = Result<()>> + Send + 'static,
	) -> Result<Uuid> {
		let result_tx = self.result_tx.clone();
		let task = Arc::new(Mutex::new(Some(task)));

		let job =
			Job::new_one_shot_async(Duration::from_secs(DELAY), move |id, _| {
				let Some(task) = task
					.clone()
					.try_lock()
					.ok()
					.and_then(|mut task| task.take())
				else {
					tracing::warn!("one-shot job function called twice");
					return Box::pin(async {})
				};

				Box::pin({
					let result_tx = result_tx.clone();

					async move {
						let _ = result_tx.send(JobMessage {
							job: id,
							result: Some(task.await),
						});
					}
				})
			})?;
		let id = job.guid();

		let _ = self.result_tx.send(JobMessage {
			job: id,
			result: None,
		});

		self.scheduler.add(job).await?;

		Ok(id)
	}

	pub async fn run_periodic<T, F>(
		&self,
		mut task: T,
		period: Duration,
	) -> Result<()>
	where
		T: FnMut() -> F + Send + Sync + 'static,
		F: Future<Output = ()> + Send + 'static,
	{
		let job = Job::new_repeated_async(period, move |_, _| Box::pin(task()))?;

		self.scheduler.add(job).await?;

		Ok(())
	}
}

struct Manager {
	result_rx: Receiver<JobMessage>,
	results: HashMap<Uuid, JobResult>,
}

impl Manager {
	fn pull_results(&mut self) {
		while let Ok(message) = self.result_rx.try_recv() {
			self.results.insert(message.job, message.result);
		}
	}

	fn job_result(&mut self, job: &Uuid) -> Option<JobResult<()>> {
		self.pull_results();
		self.results.get(job).map(|opt| match opt {
			None => None,
			Some(Ok(_)) => Some(Ok(())),
			Some(Err(_)) => Some(Err(())),
		})
	}

	fn take_job_result(&mut self, job: &Uuid) -> Option<JobResult> {
		self.pull_results();
		match self.results.get(job) {
			None => None,
			Some(None) => Some(None),
			Some(Some(_)) => self.results.remove(job),
		}
	}
}
