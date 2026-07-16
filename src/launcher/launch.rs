use std::{
    sync::{mpsc, Arc},
    thread,
};

use super::{AppId, LaunchFailure};

#[cfg(feature = "systemd-dbus")]
const SYSTEMD_START_MODE: &str = "replace";
#[cfg(feature = "systemd-dbus")]
const SYSTEMD_JOB_TIMEOUT_SECONDS: u64 = 30;

pub(crate) fn default_launch_client() -> Arc<dyn AppLaunchClient> {
    #[cfg(feature = "systemd-dbus")]
    {
        Arc::new(systemd::SystemdLaunchClient)
    }
    #[cfg(not(feature = "systemd-dbus"))]
    {
        Arc::new(StdoutLaunchClient)
    }
}

pub trait AppLaunchClient: Send + Sync + 'static {
    fn start(&self, id: &AppId) -> Result<(), LaunchFailure>;
}

#[derive(Debug, Default)]
#[cfg(not(feature = "systemd-dbus"))]
struct StdoutLaunchClient;

#[cfg(not(feature = "systemd-dbus"))]
impl AppLaunchClient for StdoutLaunchClient {
    fn start(&self, id: &AppId) -> Result<(), LaunchFailure> {
        println!("{}", id.systemd_unit_name());
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LaunchResult {
    pub(crate) id: AppId,
    pub(crate) result: Result<(), LaunchFailure>,
}

pub(crate) struct LaunchWorker {
    requests: mpsc::Sender<AppId>,
    results: mpsc::Receiver<LaunchResult>,
}

impl LaunchWorker {
    pub(crate) fn spawn(client: Arc<dyn AppLaunchClient>) -> Self {
        let (request_sender, request_receiver) = mpsc::channel::<AppId>();
        let (result_sender, result_receiver) = mpsc::channel::<LaunchResult>();

        drop(
            thread::Builder::new()
                .name("scc-app-launcher".to_owned())
                .spawn(move || {
                    while let Ok(id) = request_receiver.recv() {
                        let result = client.start(&id);
                        if result_sender.send(LaunchResult { id, result }).is_err() {
                            break;
                        }
                    }
                }),
        );

        Self {
            requests: request_sender,
            results: result_receiver,
        }
    }

    pub(crate) fn request(&self, id: AppId) -> Result<(), LaunchFailure> {
        self.requests
            .send(id)
            .map_err(|_| LaunchFailure::WorkerUnavailable)
    }

    pub(crate) fn try_result(&self) -> Result<Option<LaunchResult>, LaunchFailure> {
        match self.results.try_recv() {
            Ok(result) => Ok(Some(result)),
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => Err(LaunchFailure::WorkerUnavailable),
        }
    }
}

#[cfg(feature = "systemd-dbus")]
mod systemd {
    use std::time::Duration;

    use async_io::Timer;
    use futures_lite::{future, StreamExt};
    use zbus::zvariant::{ObjectPath, OwnedObjectPath};

    use super::*;

    #[zbus::proxy(
        interface = "org.freedesktop.systemd1.Manager",
        default_service = "org.freedesktop.systemd1",
        default_path = "/org/freedesktop/systemd1",
        gen_blocking = false
    )]
    trait SystemdManager {
        fn subscribe(&self) -> zbus::Result<()>;

        fn start_unit(&self, name: &str, mode: &str) -> zbus::Result<OwnedObjectPath>;

        #[zbus(signal)]
        fn job_removed(
            &self,
            id: u32,
            job: ObjectPath<'_>,
            unit: &str,
            result: &str,
        ) -> zbus::Result<()>;
    }

    #[derive(Debug, Default)]
    pub struct SystemdLaunchClient;

    impl AppLaunchClient for SystemdLaunchClient {
        fn start(&self, id: &AppId) -> Result<(), LaunchFailure> {
            async_io::block_on(start(id))
        }
    }

    async fn start(id: &AppId) -> Result<(), LaunchFailure> {
        let connection = zbus::Connection::system()
            .await
            .map_err(|_| LaunchFailure::BusUnavailable)?;
        let proxy = SystemdManagerProxy::new(&connection)
            .await
            .map_err(|_| LaunchFailure::BusUnavailable)?;
        let job_removed = proxy
            .receive_job_removed()
            .await
            .map_err(|_| LaunchFailure::BusUnavailable)?;
        proxy
            .subscribe()
            .await
            .map_err(|error| classify_start_error(&error))?;

        let unit = id.systemd_unit_name();
        let job = proxy
            .start_unit(&unit, SYSTEMD_START_MODE)
            .await
            .map_err(|error| classify_start_error(&error))?;

        let completions = job_removed.map(|signal| {
            let args = signal.args().map_err(|_| LaunchFailure::JobFailed)?;
            Ok(JobCompletion {
                job: args.job().as_str().to_owned(),
                result: (*args.result()).to_owned(),
            })
        });
        wait_for_job_completion(
            job.as_str(),
            completions,
            Timer::after(Duration::from_secs(SYSTEMD_JOB_TIMEOUT_SECONDS)),
        )
        .await
    }

    #[derive(Debug, PartialEq, Eq)]
    struct JobCompletion {
        job: String,
        result: String,
    }

    async fn wait_for_job_completion<S, T>(
        expected_job: &str,
        mut completions: S,
        timeout: T,
    ) -> Result<(), LaunchFailure>
    where
        S: futures_lite::Stream<Item = Result<JobCompletion, LaunchFailure>> + Unpin,
        T: std::future::Future,
    {
        let matching_completion = async {
            while let Some(completion) = completions.next().await {
                let completion = completion?;
                if completion.job == expected_job {
                    return classify_job_result(&completion.result);
                }
            }
            Err(LaunchFailure::JobFailed)
        };
        let timeout = async {
            timeout.await;
            Err(LaunchFailure::TimedOut)
        };

        future::race(matching_completion, timeout).await
    }

    fn classify_start_error(error: &zbus::Error) -> LaunchFailure {
        match error {
            zbus::Error::MethodError(name, _, _) => classify_method_error_name(name.as_str()),
            _ => LaunchFailure::BusUnavailable,
        }
    }

    fn classify_method_error_name(name: &str) -> LaunchFailure {
        match name {
            "org.freedesktop.systemd1.NoSuchUnit"
            | "org.freedesktop.systemd1.LoadFailed"
            | "org.freedesktop.systemd1.UnitMasked" => LaunchFailure::UnitUnavailable,
            _ => LaunchFailure::RequestRejected,
        }
    }

    fn classify_job_result(result: &str) -> Result<(), LaunchFailure> {
        if result == "done" {
            Ok(())
        } else {
            Err(LaunchFailure::JobFailed)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::future;

        use futures_lite::stream;

        #[test]
        fn classifies_successful_and_failed_job_results() {
            assert_eq!(classify_job_result("done"), Ok(()));
            for result in ["failed", "dependency", "timeout", "canceled"] {
                assert_eq!(classify_job_result(result), Err(LaunchFailure::JobFailed));
            }
        }

        #[test]
        fn classifies_unit_and_request_method_errors() {
            for name in [
                "org.freedesktop.systemd1.NoSuchUnit",
                "org.freedesktop.systemd1.LoadFailed",
                "org.freedesktop.systemd1.UnitMasked",
            ] {
                assert_eq!(
                    classify_method_error_name(name),
                    LaunchFailure::UnitUnavailable
                );
            }
            assert_eq!(
                classify_method_error_name("org.freedesktop.DBus.Error.AccessDenied"),
                LaunchFailure::RequestRejected
            );
        }

        #[test]
        fn keeps_start_mode_and_timeout_fixed() {
            assert_eq!(SYSTEMD_START_MODE, "replace");
            assert_eq!(SYSTEMD_JOB_TIMEOUT_SECONDS, 30);
        }

        #[test]
        fn ignores_other_jobs_before_accepting_the_expected_job() {
            let completions = stream::iter([
                Ok(completion("/job/other", "failed")),
                Ok(completion("/job/expected", "done")),
            ]);

            let result = async_io::block_on(wait_for_job_completion(
                "/job/expected",
                completions,
                future::pending::<()>(),
            ));

            assert_eq!(result, Ok(()));
        }

        #[test]
        fn reports_failure_for_the_expected_job() {
            let completions = stream::iter([Ok(completion("/job/expected", "dependency"))]);

            let result = async_io::block_on(wait_for_job_completion(
                "/job/expected",
                completions,
                future::pending::<()>(),
            ));

            assert_eq!(result, Err(LaunchFailure::JobFailed));
        }

        #[test]
        fn reports_failure_when_the_completion_stream_ends() {
            let completions = stream::empty();

            let result = async_io::block_on(wait_for_job_completion(
                "/job/expected",
                completions,
                future::pending::<()>(),
            ));

            assert_eq!(result, Err(LaunchFailure::JobFailed));
        }

        #[test]
        fn reports_signal_decode_failures() {
            let completions = stream::iter([Err(LaunchFailure::JobFailed)]);

            let result = async_io::block_on(wait_for_job_completion(
                "/job/expected",
                completions,
                future::pending::<()>(),
            ));

            assert_eq!(result, Err(LaunchFailure::JobFailed));
        }

        #[test]
        fn reports_timeout_without_waiting_for_a_real_timer() {
            let completions = stream::pending();

            let result = async_io::block_on(wait_for_job_completion(
                "/job/expected",
                completions,
                future::ready(()),
            ));

            assert_eq!(result, Err(LaunchFailure::TimedOut));
        }

        fn completion(job: &str, result: &str) -> JobCompletion {
            JobCompletion {
                job: job.to_owned(),
                result: result.to_owned(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        collections::VecDeque,
        sync::Mutex,
        time::{Duration, Instant},
    };

    struct FakeClient {
        calls: Arc<Mutex<Vec<String>>>,
        results: Mutex<VecDeque<Result<(), LaunchFailure>>>,
    }

    impl AppLaunchClient for FakeClient {
        fn start(&self, id: &AppId) -> Result<(), LaunchFailure> {
            self.calls
                .lock()
                .expect("calls lock should be available")
                .push(id.systemd_unit_name());
            self.results
                .lock()
                .expect("results lock should be available")
                .pop_front()
                .unwrap_or(Ok(()))
        }
    }

    #[test]
    fn processes_requests_in_order_and_continues_after_failure() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let client = Arc::new(FakeClient {
            calls: Arc::clone(&calls),
            results: Mutex::new(VecDeque::from([Err(LaunchFailure::JobFailed), Ok(())])),
        });
        let worker = LaunchWorker::spawn(client);
        worker.request("audio".parse().unwrap()).unwrap();
        worker.request("network".parse().unwrap()).unwrap();

        let first = wait_for_result(&worker);
        let second = wait_for_result(&worker);

        assert_eq!(first.id.as_str(), "audio");
        assert_eq!(first.result, Err(LaunchFailure::JobFailed));
        assert_eq!(second.id.as_str(), "network");
        assert_eq!(second.result, Ok(()));
        assert_eq!(
            *calls.lock().expect("calls lock should be available"),
            ["scc-app@audio.service", "scc-app@network.service"]
        );
    }

    fn wait_for_result(worker: &LaunchWorker) -> LaunchResult {
        let deadline = Instant::now() + Duration::from_secs(1);
        loop {
            if let Some(result) = worker.try_result().expect("worker should remain connected") {
                return result;
            }
            assert!(Instant::now() < deadline, "worker result timed out");
            thread::sleep(Duration::from_millis(1));
        }
    }
}
