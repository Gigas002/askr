//! `org.gnome.keyring.SystemPrompter` D-Bus service over `zbus` 6.
//!
//! Wire-compatible with both `oo7-daemon` and `gnome-keyring-daemon`:
//! - Accepts both single-wrapped `Variant<T>` (`oo7`) and double-wrapped `Variant<Variant<T>>`
//!   (libgcr / `gnome-keyring-daemon`) property dictionaries.
//! - Emits double-wrapped `Variant<Variant<T>>` reply properties, which both `gnome-keyring`
//!   and `oo7`'s `double_value_optional` decode cleanly.
//! - Uses pure-Rust `[sx-aes-1]` (`GcrSecretExchange`) from `askr-core`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use askr_core::{
    CallerPolicy, GcrSecretExchange, PasswordStrength, PromptMode, PromptOutcome, PromptSpec,
    sanitize_single_line, sanitize_text,
};
use futures_util::StreamExt;
use tokio::sync::Semaphore;
use zbus::connection::Builder;
use zbus::fdo::RequestNameFlags;
use zbus::message::Header;
use zbus::names::BusName;
use zbus::{Connection, OwnedObjectPath, OwnedVariant, Variant};

use crate::error::AppError;
use crate::prompter::{CancelToken, PromptUi};

#[cfg(test)]
mod tests;

/// Well-known session bus name claimed by the system keyring prompter.
pub const BUS_NAME: &str = "org.gnome.keyring.SystemPrompter";
/// Object path exporting `org.gnome.keyring.internal.Prompter`.
pub const OBJECT_PATH: &str = "/org/gnome/keyring/Prompter";
const CALLBACK_INTERFACE: &str = "org.gnome.keyring.internal.Prompter.Callback";

type SessionKey = (String, String);

/// Configuration for the keyring prompter D-Bus service.
#[derive(Debug, Clone, Default)]
pub struct KeyringConfig {
    /// Caller authorization policy (defaults to `oo7-daemon` and `gnome-keyring-daemon`).
    pub caller_policy: CallerPolicy,
}

pub(crate) struct Shared {
    sessions: Mutex<HashMap<SessionKey, GcrSecretExchange>>,
    active: Mutex<HashMap<SessionKey, CancelToken>>,
}

impl Shared {
    fn new() -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
            active: Mutex::new(HashMap::new()),
        }
    }

    pub(crate) fn cleanup_caller(&self, sender: &str) {
        let keys: Vec<SessionKey> = {
            let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
            let keys: Vec<SessionKey> = sessions
                .keys()
                .filter(|(name, _)| name == sender)
                .cloned()
                .collect();
            for key in &keys {
                sessions.remove(key);
            }
            keys
        };
        if keys.is_empty() {
            return;
        }
        let mut active = self.active.lock().unwrap_or_else(|e| e.into_inner());
        for key in &keys {
            if let Some(cancel) = active.remove(key) {
                cancel.trigger();
            }
        }
    }
}

/// D-Bus object implementing `org.gnome.keyring.internal.Prompter`.
pub struct KeyringPrompterService {
    ui: Arc<dyn PromptUi>,
    policy: CallerPolicy,
    shared: Arc<Shared>,
    dialog_slot: Arc<Semaphore>,
    handle: tokio::runtime::Handle,
}

impl KeyringPrompterService {
    /// Construct a new prompter service backed by `ui` and caller `policy`.
    #[must_use]
    pub fn new(
        ui: Arc<dyn PromptUi>,
        policy: CallerPolicy,
        handle: tokio::runtime::Handle,
    ) -> Self {
        Self {
            ui,
            policy,
            shared: Arc::new(Shared::new()),
            dialog_slot: Arc::new(Semaphore::new(1)),
            handle,
        }
    }

    pub(crate) fn shared(&self) -> Arc<Shared> {
        self.shared.clone()
    }
}

#[zbus::interface(name = "org.gnome.keyring.internal.Prompter")]
impl KeyringPrompterService {
    #[zbus(name = "BeginPrompting")]
    async fn begin_prompting(
        &self,
        callback: OwnedObjectPath,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> zbus::fdo::Result<()> {
        let Some(key) = session_key(&header, &callback) else {
            return Ok(());
        };
        if !is_authorized(connection, &self.policy, &key.0).await {
            tracing::warn!(sender = %key.0, "refusing keyring prompt from unauthorized caller");
            return Err(zbus::fdo::Error::AccessDenied(
                "Caller is not authorized to use system keyring prompter".into(),
            ));
        }

        let message = {
            let mut sessions = self
                .shared
                .sessions
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if sessions.contains_key(&key) {
                return Err(zbus::fdo::Error::Failed(
                    "Already begun prompting for this prompt callback".into(),
                ));
            }
            let exchange = GcrSecretExchange::generate();
            let message = exchange.public_message();
            sessions.insert(key.clone(), exchange);
            message
        };

        let connection = connection.clone();
        self.handle.spawn(async move {
            prompt_ready(&connection, &key, "", &message, HashMap::new()).await;
        });
        Ok(())
    }

    #[zbus(name = "PerformPrompt")]
    async fn perform_prompt(
        &self,
        callback: OwnedObjectPath,
        r#type: String,
        properties: HashMap<String, OwnedVariant>,
        exchange: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> zbus::fdo::Result<()> {
        let Some(key) = session_key(&header, &callback) else {
            return Ok(());
        };
        if !is_authorized(connection, &self.policy, &key.0).await {
            tracing::warn!(sender = %key.0, "refusing PerformPrompt from unauthorized caller");
            return Err(zbus::fdo::Error::AccessDenied(
                "Caller is not authorized to use system keyring prompter".into(),
            ));
        }

        let mode = match r#type.as_str() {
            "password" => {
                let is_new = read_bool(&properties, "password-new");
                PromptMode::Password {
                    masked: true,
                    confirm: is_new,
                    show_strength: is_new,
                }
            }
            "confirm" => PromptMode::Confirm,
            _ => {
                return Err(zbus::fdo::Error::InvalidArgs(
                    "Invalid prompt type argument".into(),
                ));
            }
        };

        let Some(session) = self
            .shared
            .sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&key)
            .cloned()
        else {
            return Err(zbus::fdo::Error::Failed(
                "Not begun prompting for this prompt callback".into(),
            ));
        };

        let transport_key = session.transport_key(&exchange).map_err(|_| {
            zbus::fdo::Error::InvalidArgs("Invalid secret exchange received".into())
        })?;

        let spec = build_spec(&properties, mode);
        let has_choice = spec.choice_label.is_some();

        let cancel = CancelToken::new();
        {
            let mut active = self.shared.active.lock().unwrap_or_else(|e| e.into_inner());
            if active.contains_key(&key) {
                return Err(zbus::fdo::Error::Failed(
                    "Already performing a prompt for this prompt callback".into(),
                ));
            }
            active.insert(key.clone(), cancel.clone());
        }

        let ui = self.ui.clone();
        let shared = self.shared.clone();
        let slot = self.dialog_slot.clone();
        let connection = connection.clone();
        let prompt_cancel = cancel.clone();

        self.handle.spawn(async move {
            let Ok(_permit) = slot.acquire().await else {
                shared
                    .active
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&key);
                return;
            };

            if cancel.is_cancelled() {
                shared
                    .active
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&key);
                return;
            }

            let outcome = tokio::task::spawn_blocking(move || ui.prompt(spec, &prompt_cancel))
                .await
                .unwrap_or(PromptOutcome::Cancelled);

            shared
                .active
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&key);

            if cancel.is_cancelled() {
                return;
            }

            let (reply, message, props) = match outcome {
                PromptOutcome::Submitted {
                    secret: Some(secret),
                    choice,
                } => {
                    let strength = PasswordStrength::estimate(secret.expose()).gcr_score();
                    match session.encrypted_message(&transport_key, &secret) {
                        Ok(encrypted) => (
                            "yes",
                            encrypted,
                            reply_properties(Some(strength), has_choice.then_some(choice)),
                        ),
                        Err(err) => {
                            tracing::error!(error = %err, "failed to encrypt keyring secret");
                            ("no", session.public_message(), HashMap::new())
                        }
                    }
                }
                PromptOutcome::Submitted {
                    secret: None,
                    choice,
                } => (
                    "yes",
                    session.public_message(),
                    reply_properties(None, has_choice.then_some(choice)),
                ),
                PromptOutcome::Cancelled
                | PromptOutcome::Rejected
                | PromptOutcome::SwitchIdentity(_) => {
                    ("no", session.public_message(), HashMap::new())
                }
            };

            prompt_ready(&connection, &key, reply, &message, props).await;
        });

        Ok(())
    }

    #[zbus(name = "StopPrompting")]
    async fn stop_prompting(
        &self,
        callback: OwnedObjectPath,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) {
        let Some(key) = session_key(&header, &callback) else {
            return;
        };
        self.shared
            .sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&key);

        if let Some(cancel) = self
            .shared
            .active
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&key)
        {
            cancel.trigger();
        }

        let connection = connection.clone();
        self.handle.spawn(async move {
            prompt_done(&connection, &key).await;
        });
    }
}

/// Run the `org.gnome.keyring.SystemPrompter` daemon until the bus closes or `shutdown` resolves.
///
/// # Errors
///
/// Returns [`AppError::KeyringDbus`] if connecting to the session bus or acquiring the well-known
/// bus name fails.
pub async fn serve(ui: Arc<dyn PromptUi>, config: KeyringConfig) -> Result<(), AppError> {
    let service =
        KeyringPrompterService::new(ui, config.caller_policy, tokio::runtime::Handle::current());
    let shared = service.shared();

    let connection = Builder::session()
        .serve_at(OBJECT_PATH, service)
        .build()
        .await
        .map_err(|e| AppError::KeyringDbus(e.to_string()))?;

    tokio::spawn(watch_callers(connection.clone(), shared));

    connection
        .request_name_with_flags(
            BUS_NAME,
            RequestNameFlags::ALLOW_REPLACEMENT | RequestNameFlags::REPLACE_EXISTING,
        )
        .await
        .map_err(|e| AppError::KeyringDbus(e.to_string()))?;

    tracing::info!(
        bus_name = BUS_NAME,
        object_path = OBJECT_PATH,
        "keyring prompter ready"
    );
    std::future::pending::<()>().await;
    Ok(())
}

async fn watch_callers(connection: Connection, shared: Arc<Shared>) {
    let Ok(dbus) = zbus::fdo::DBusProxy::new(&connection).await else {
        return;
    };
    let Ok(mut changes) = dbus.receive_name_owner_changed().await else {
        return;
    };
    while let Some(signal) = changes.next().await {
        let Ok(args) = signal.args() else {
            continue;
        };
        if args.new_owner().is_none() {
            shared.cleanup_caller(args.name().as_str());
        }
    }
}

async fn is_authorized(connection: &Connection, policy: &CallerPolicy, sender: &str) -> bool {
    if policy.allow_any_caller {
        return true;
    }
    let Ok(bus_name) = BusName::try_from(sender) else {
        return false;
    };
    let Ok(proxy) = zbus::fdo::DBusProxy::new(connection).await else {
        return false;
    };
    let Ok(pid) = proxy.get_connection_unix_process_id(bus_name).await else {
        return false;
    };
    let exe = std::fs::read_link(format!("/proc/{pid}/exe")).ok();
    let basename = exe
        .as_deref()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str());
    policy.is_authorized(basename)
}

fn session_key(header: &Header<'_>, callback: &OwnedObjectPath) -> Option<SessionKey> {
    let sender = header.sender()?.to_string();
    Some((sender, callback.as_str().to_owned()))
}

/// Unwrap one extra `Variant` layer if present (handles libgcr's double-wrapped variant quirk
/// while also accepting `oo7-daemon`'s standard single-wrapped variants).
fn unwrap_maybe_nested<'a>(val: &'a Variant<'a>) -> Variant<'a> {
    if let Ok(inner) = val.downcast_ref::<Variant<'_>>() {
        inner
            .try_clone()
            .unwrap_or_else(|_| val.try_clone().expect("variant clone"))
    } else {
        val.try_clone().expect("variant clone")
    }
}

pub(crate) fn read_string(properties: &HashMap<String, OwnedVariant>, key: &str) -> Option<String> {
    let owned = properties.get(key)?;
    let unwrapped = unwrap_maybe_nested(owned);
    String::try_from(unwrapped)
        .ok()
        .filter(|s| !s.trim().is_empty())
}

pub(crate) fn read_bool(properties: &HashMap<String, OwnedVariant>, key: &str) -> bool {
    let Some(owned) = properties.get(key) else {
        return false;
    };
    let unwrapped = unwrap_maybe_nested(owned);
    bool::try_from(unwrapped).unwrap_or(false)
}

pub(crate) fn build_spec(
    properties: &HashMap<String, OwnedVariant>,
    mode: PromptMode,
) -> PromptSpec {
    let heading = read_string(properties, "message")
        .or_else(|| read_string(properties, "title"))
        .unwrap_or_else(|| "Unlock Keyring".to_owned());
    let default_continue = match mode {
        PromptMode::Password { confirm: true, .. } => "Create",
        PromptMode::Password { .. } => "Unlock",
        PromptMode::Confirm | PromptMode::Message | PromptMode::Waiting => "Continue",
    };

    PromptSpec {
        mode,
        heading: sanitize_single_line(&heading),
        description: read_string(properties, "description").map(|d| sanitize_text(&d)),
        warning: read_string(properties, "warning").map(|w| sanitize_text(&w)),
        info_lines: Vec::new(),
        placeholder: "Password".to_owned(),
        repeat_placeholder: "Confirm password".to_owned(),
        continue_label: read_string(properties, "continue-label")
            .map(|s| sanitize_single_line(&s))
            .unwrap_or_else(|| default_continue.to_owned()),
        cancel_label: read_string(properties, "cancel-label")
            .map(|s| sanitize_single_line(&s))
            .unwrap_or_else(|| "Cancel".to_owned()),
        choice_label: read_string(properties, "choice-label").map(|s| sanitize_single_line(&s)),
        initial_choice: read_bool(properties, "choice-chosen"),
        ..PromptSpec::unlock("", None)
    }
}

fn nested_variant(value: Variant<'static>) -> OwnedVariant {
    OwnedVariant::try_from(Variant::new(value)).expect("nested variant is valid")
}

pub(crate) fn reply_properties(
    strength: Option<i32>,
    choice: Option<bool>,
) -> HashMap<String, OwnedVariant> {
    let mut properties = HashMap::new();
    if let Some(strength) = strength {
        properties.insert(
            "password-strength".to_owned(),
            nested_variant(Variant::new(strength)),
        );
    }
    if let Some(choice) = choice {
        properties.insert(
            "choice-chosen".to_owned(),
            nested_variant(Variant::new(choice)),
        );
    }
    properties
}

async fn prompt_ready(
    connection: &Connection,
    key: &SessionKey,
    reply: &str,
    exchange: &str,
    properties: HashMap<String, OwnedVariant>,
) {
    let (sender, path) = key;
    if let Err(error) = connection
        .call_method(
            Some(sender.as_str()),
            path.as_str(),
            Some(CALLBACK_INTERFACE),
            "PromptReady",
            &(reply, properties, exchange),
        )
        .await
    {
        tracing::warn!(sender = %sender, path = %path, error = %error, "PromptReady call failed");
    }
}

async fn prompt_done(connection: &Connection, key: &SessionKey) {
    let (sender, path) = key;
    if let Err(error) = connection
        .call_method(
            Some(sender.as_str()),
            path.as_str(),
            Some(CALLBACK_INTERFACE),
            "PromptDone",
            &(),
        )
        .await
    {
        tracing::warn!(sender = %sender, path = %path, error = %error, "PromptDone call failed");
    }
}
