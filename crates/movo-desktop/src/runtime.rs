use crate::i18n::tr;
use meridian_toolkit::RemoteSender;
use movo_core::client::RezkaClient;
use movo_core::error::ClientError;
use std::future::Future;
use std::sync::{Arc, OnceLock};
use tokio::runtime::{Builder, Runtime};

/// Identity of the signed-in account at a point in time.
///
/// Requests capture the account they started under so an in-flight response can
/// never land after a sign-in, sign-out, or account switch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub generation: u64,
    pub user_id: String,
}

#[derive(Debug)]
pub struct Guarded<T> {
    pub account: Option<Account>,
    pub result: Result<T, ClientError>,
}

pub fn runtime() -> &'static Runtime {
    static RT: OnceLock<Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        Builder::new_multi_thread()
            .worker_threads(2)
            .max_blocking_threads(4)
            .thread_name("movo-core")
            .enable_all()
            .build()
            .expect("Tokio runtime for movo-core")
    })
}

pub fn account_of(client: &RezkaClient) -> Option<Account> {
    client.user().map(|user| Account {
        generation: client.account_generation(),
        user_id: user.user_id,
    })
}

/// Whether a result produced under `account` still belongs on screen.
///
/// Requests started signed out carry only public data and stay valid across
/// startup session restoration.
pub fn accepts(client: &RezkaClient, account: &Option<Account>) -> bool {
    account.is_none() || &account_of(client) == account
}

pub fn spawn_guarded<T, M, F, Fut, Map>(
    remote: RemoteSender<M>,
    client: Arc<RezkaClient>,
    expected: Option<Account>,
    request: F,
    map: Map,
) where
    T: Send + 'static,
    M: Clone + Send + 'static,
    F: FnOnce(Arc<RezkaClient>) -> Fut + Send + 'static,
    Fut: Future<Output = Result<T, ClientError>> + Send + 'static,
    Map: FnOnce(Guarded<T>) -> M + Send + 'static,
{
    let handle = runtime();
    handle.spawn(async move {
        let task_account = expected.clone();
        let joined = tokio::spawn(async move {
            if task_account.is_some() && account_of(&client) != task_account {
                return Err(ClientError::from(tr!("err-account-changed")));
            }
            request(client).await
        })
        .await;
        let result = joined.unwrap_or_else(|_| Err(ClientError::from(tr!("err-request-stopped"))));
        let _ = remote.send(map(Guarded {
            account: expected,
            result,
        }));
    });
}

pub fn spawn_async<T, M, Fut, Map>(remote: RemoteSender<M>, future: Fut, map: Map)
where
    T: Send + 'static,
    M: Clone + Send + 'static,
    Fut: Future<Output = T> + Send + 'static,
    Map: FnOnce(T) -> M + Send + 'static,
{
    runtime().spawn(async move {
        let value = future.await;
        let _ = remote.send(map(value));
    });
}

pub fn spawn_blocking<T, M, F, Map>(remote: RemoteSender<M>, work: F, map: Map)
where
    T: Send + 'static,
    M: Clone + Send + 'static,
    F: FnOnce() -> T + Send + 'static,
    Map: FnOnce(Option<T>) -> M + Send + 'static,
{
    runtime().spawn(async move {
        let result = tokio::task::spawn_blocking(work).await.ok();
        let _ = remote.send(map(result));
    });
}
