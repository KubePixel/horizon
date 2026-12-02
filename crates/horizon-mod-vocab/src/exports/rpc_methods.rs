pub use parts::{ModRpcMethod, RpcError, RpcMethodHandler};
mod __private {
    pub mod game {
        pub use crate::parts::mod_rpc_methods;
    }
}
