//! Permission nodes (`docs/design/mod-api/permission-nodes.md`): named, typed questions a
//! server-side mod asks about a player, NeoForge's `PermissionGatherEvent.Nodes`. A node is
//! registered once with its default answer; `player.permission(host, name, kind)` asks it.
//! Boolean, integer, string and text component nodes; the built-in handler (each node's default)
//! or a selected mod handler answers them, for online players and offline UUIDs. Contexts come
//! later.

/// A node's value type: with its name, a node's identity (the same name may name a Boolean and an
/// integer node, which are different nodes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum PermissionKind {
    /// A yes or no.
    Bool,
    /// A number (a limit, a count).
    Int,
    /// A string (a prefix, a home name; NeoForge's `PermissionTypes.STRING`).
    String,
    /// A text component (a styled prefix; NeoForge's `PermissionTypes.COMPONENT`).
    Text,
}

/// A node's answer, of its kind.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum PermissionValue {
    /// A Boolean node's answer.
    Bool(bool),
    /// An integer node's answer.
    Int(i32),
    /// A string node's answer.
    String(String),
    /// A text component node's answer.
    Text(crate::Text),
}

impl PermissionValue {
    /// The kind of node this answers.
    pub fn kind(&self) -> PermissionKind {
        match self {
            Self::Bool(_) => PermissionKind::Bool,
            Self::Int(_) => PermissionKind::Int,
            Self::String(_) => PermissionKind::String,
            Self::Text(_) => PermissionKind::Text,
        }
    }
}

/// What a node answers when nothing else decides (the built-in handler's answer).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum PermissionDefault {
    /// A Boolean node: yes for a player whose permission level is at least this (0 to 4,
    /// vanilla's `hasPermissions`), no otherwise.
    Level(u8),
    /// The same answer for every player.
    Value(PermissionValue),
}

/// A permission node a mod registers with `Registrar::register_permission_node`: its name, a
/// case-sensitive dot-separated id (`mymod.command.home`, no namespace rule or wildcard), and
/// its default answer.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct PermissionNode {
    /// The node's name.
    pub name: String,
    /// Its default answer, which also gives its kind.
    pub default: PermissionDefault,
    /// The context keys a query may give it (NeoForge's `PermissionDynamicContextKey`s): a
    /// handler sees only these, each with a value of its kind.
    pub contexts: Vec<PermissionContextKey>,
}

/// A context key a node declares: its name and the kind of value a query gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct PermissionContextKey {
    /// The key's name, unique on its node.
    pub name: String,
    /// The kind of value it takes.
    pub kind: PermissionKind,
}

/// One context a query gives a node (NeoForge's `PermissionDynamicContext`): a declared key's
/// value, such as the level or the target a command acts on.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct PermissionContext {
    /// The key's name.
    pub key: String,
    /// Its value, of the key's kind.
    pub value: PermissionValue,
}

impl PermissionContext {
    /// Context `key` with `value`.
    pub fn new(key: &str, value: PermissionValue) -> Self {
        Self {
            key: key.into(),
            value,
        }
    }
}

impl PermissionNode {
    /// A Boolean node granted to players of permission level `level` or more.
    pub fn level(name: &str, level: u8) -> Self {
        Self {
            name: name.into(),
            default: PermissionDefault::Level(level),
            contexts: Vec::new(),
        }
    }
    /// A node of `value`'s kind that answers `value` by default.
    pub fn value(name: &str, value: PermissionValue) -> Self {
        Self {
            name: name.into(),
            default: PermissionDefault::Value(value),
            contexts: Vec::new(),
        }
    }
    /// The same node, taking context `name` of `kind` from a query (`PermissionDynamicContextKey`).
    /// A repeated name refuses the node at registration.
    pub fn with_context(mut self, name: &str, kind: PermissionKind) -> Self {
        self.contexts.push(PermissionContextKey {
            name: name.into(),
            kind,
        });
        self
    }
    /// The node's kind.
    pub fn kind(&self) -> PermissionKind {
        match &self.default {
            PermissionDefault::Level(_) => PermissionKind::Bool,
            PermissionDefault::Value(value) => value.kind(),
        }
    }
    /// Whether the name is a valid node name: dot-separated non-empty parts of ASCII letters,
    /// digits, `_` and `-`.
    pub fn valid_name(name: &str) -> bool {
        !name.is_empty()
            && name.split('.').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            })
    }
}

/// Why a permission query has no answer. A protected operation treats it as refused; it is
/// never a grant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum PermissionError {
    /// No mod registered a node of that name and kind.
    Unregistered,
    /// The player handle is stale or the player isn't available.
    UnavailablePlayer,
    /// Asked on a client: clients can't authorize server actions.
    Client,
    /// The selected handler failed: it panicked or answered a value of another kind.
    Handler,
}

/// A wasm handler's refused or trapped call is the handler failing, never a grant.
impl From<(crate::Identifier, String)> for PermissionError {
    fn from(_: (crate::Identifier, String)) -> Self {
        Self::Handler
    }
}

impl crate::NoBackend for PermissionError {
    /// No game: no player to answer for.
    fn no_backend() -> Self {
        Self::UnavailablePlayer
    }
}

/// A permission policy a mod offers (NeoForge's `IPermissionHandler`, from
/// `PermissionGatherEvent.Handler`): registered with `Registrar::register_permission_handler`,
/// it answers every node once the server configuration selects it (`[permissions] handler` in a
/// dedicated server's `server.toml`, or in a single player or LAN world's
/// `serverconfig/horizon-server.toml`). Without a selection the built-in handler answers each
/// node's default.
pub trait PermissionHandler: Send + Sync + 'static {
    /// The answer to registered node `node` for the player of `uuid`; `online` is their handle
    /// when the query came through one, and `default` the built-in handler's answer (the node's
    /// default, by their permission level). `contexts` are the query's contexts the node declares,
    /// each of its key's kind; the others are left out. Return a value of the node's kind: another
    /// kind, or a panic, is `PermissionError::Handler`, never a grant. An error is passed to the
    /// asker.
    fn permission(
        &self,
        node: &PermissionNode,
        uuid: u128,
        online: Option<crate::PlayerRef>,
        default: PermissionValue,
        contexts: &[PermissionContext],
    ) -> Result<PermissionValue, PermissionError>;
}

/// A node's own answer, written by its mod (NeoForge's `PermissionResolver`, a node's default):
/// registered with `Registrar::register_permission_resolver`, the built-in handler asks it in
/// place of the node's declared default, and a selected handler receives its answer as
/// `default`.
pub trait PermissionResolver: Send + Sync + 'static {
    /// The node's answer for the player of `uuid`: `online` is their handle when the query came
    /// through one, `level` their permission level (an online player's own, else the operator
    /// list's), and `contexts` the query's contexts the node declares. Return a value of the
    /// node's kind; another kind, an error or a panic is `PermissionError::Handler`.
    fn resolve(
        &self,
        uuid: u128,
        online: Option<crate::PlayerRef>,
        level: u8,
        contexts: &[PermissionContext],
    ) -> Result<PermissionValue, PermissionError>;
}
