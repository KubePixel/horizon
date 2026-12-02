//! Client main render target configuration.

pub trait Hooks {
    /// Ask for capabilities of the renderer's main render target, once at client startup,
    /// before the renderer allocates it (NeoForge's `ConfigureMainRenderTargetEvent`): push each
    /// [`MainTargetRequest`] into `event.requests`. The only request is
    /// [`MainTargetRequest::Stencil`]. When any mod asks for it the main depth attachment gains a
    /// stencil aspect; with no request nothing changes, in format or cost. The colour format,
    /// sample count, extent and other attachments are the renderer's.
    #[notes = r#"## Main render target

`Hooks::configure_main_render_target` is the counterpart of NeoForge's
`ConfigureMainRenderTargetEvent`, whose stencil request gives the main target a stencil buffer
(portals, outlines, masks). It is asked once at startup, before the target exists.

```rust,ignore
fn configure_main_render_target(
    &self,
    _context: &RegistrationContext,
    event: &mut ConfigureMainRenderTargetEvent<'_>,
) {
    event.requests.push(MainTargetRequest::Stencil);
}
```

A mod then draws with it through `RenderPipeline::with_stencil` on its own render pipelines
(`register_render_pipelines`): a reference value, a compare function and the three stencil
operations. A pipeline with stencil state is refused, naming the pipeline, when no mod requested
stencil or the device has no stencil format. Vanilla's own drawing never tests or writes the
stencil."#]
    #[hook(
        side = "client",
        contract = "collect",
        out = "requests",
        context = "registration",
        neoforge = "none (ConfigureMainRenderTargetEvent: the stencil request is taken, but the main depth target does not switch to a stencil format yet)"
    )]
    fn configure_main_render_target();
}
