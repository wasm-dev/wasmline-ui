//! Build models, stored-record conversion, task lifecycle and compiler execution.
//! Submission still spawns a Tokio task behind the process-local semaphore;
//! there is no recovered SQLite queue and no guest-instance execution service.

mod execute;
mod lifecycle;
mod model;
mod record;

pub use lifecycle::{cancel_job, request_shutdown, retry_job, submit_job};
pub use model::*;
pub use record::{profile_to_proto, runtime_contract_to_proto_with_raw_abi};
