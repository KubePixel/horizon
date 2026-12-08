pub use client::baked_models::{
    BakedItemQuads, BakedModelEditError, BakedModelKey, BakedModelQuad, BakedModelView,
    BakedModels, BakedQuadChange, NewBakedQuad,
};
mod __private {
    mod built {
        pub use crate::client::baked_models::built::{
            BakedItemQuadsAccess, BakedModelFaces, BakedModelsAccess, baked_model_quad,
        };
    }
}
