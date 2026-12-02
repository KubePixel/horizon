//! Concrete management method registration; the frozen list stays in the vocabulary.
use super::*;

impl RpcMethodsRegistrar for PartRegistrar {
    fn rpc_method(
        &mut self,
        name: &str,
        description: &str,
        param: Option<(&str, &str)>,
        result: Option<(&str, &str)>,
        handler: Arc<dyn RpcMethodHandler>,
    ) {
        let id = match self.owned_declaration_id(name) {
            Ok(id) => id,
            Err(error) => {
                self.refused.push(error);
                return;
            }
        };
        if self.parts.rpc_methods.iter().any(|m| *m.name == *id) {
            self.refused.push(format!(
                "{} registered management method {id} twice",
                self.mod_id
            ));
            return;
        }
        let pair = |(n, s): (&str, &str)| (Box::from(n), Box::from(s));
        self.parts.rpc_methods.push(RpcMethodPart {
            mod_index: self.mod_index,
            name: id.as_str().into(),
            description: description.into(),
            param: param.map(pair),
            result: result.map(pair),
            handler,
        });
    }
}
