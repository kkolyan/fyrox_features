use fyrox::asset::io::ResourceIo;
use fyrox::asset::loader::{BoxedLoaderFuture, LoaderPayload, ResourceLoader};
use fyrox::asset::state::LoadError;
use fyrox::asset::{Resource, ResourceData};
use fyrox::core::io;
use fyrox::core::pool::Handle;
use fyrox::scene::node::Node;
use fyrox::{
    core::{reflect::prelude::*, type_traits::prelude::*, visitor::prelude::*},
    event::Event,
    script::{ScriptContext, ScriptDeinitContext, ScriptTrait},
};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Default, Debug, Clone, Visit, Reflect, TypeUuidProvider)]
// Every resource must provide a unique identifier, that is used for dynamic type
// casting, serialization, etc.
#[type_uuid(id = "15551157-651b-4f1d-a5fb-6874fbfe8637")]
pub struct CustomResource {
    // You resource must store the path.
    path: PathBuf,
    some_data: String,
    some_number: f32,
    some_node: Handle<Node>,
    some_resource: Option<Resource<CustomResource>>,
    more_data: Vec<f32>,
}

impl ResourceData for CustomResource {
    fn type_uuid(&self) -> Uuid {
        <Self as TypeUuidProvider>::type_uuid()
    }

    fn save(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        Ok(())
    }

    fn can_be_saved(&self) -> bool {
        true
    }

    fn try_clone_box(&self) -> Option<Box<dyn ResourceData>> {
        Some(Box::new(self.clone()))
    }
}

pub struct CustomResourceLoader;

impl ResourceLoader for CustomResourceLoader {
    fn extensions(&self) -> &[&str] {
        // An array of extensions, supported by this loader. There could be any number of extensions
        // since sometimes multiple extensions map to a single resource (for instance, jpg, png, bmp, are
        // all images).
        &["my_resource"]
    }

    fn data_type_uuid(&self) -> Uuid {
        <CustomResource as TypeUuidProvider>::type_uuid()
    }

    fn load(&self, path: PathBuf, io: Arc<dyn ResourceIo>) -> BoxedLoaderFuture {
        Box::pin(async move {
            println!("Loading {:?}", path);
            match io.load_file(&path).await {
                Ok(content) => {
                    println!("Loaded!");
                    let my_resource = CustomResource {
                        path,
                        some_data: String::from_utf8(content).unwrap(),
                        some_number: 0.0,
                        some_node: Default::default(),
                        some_resource: None,
                        more_data: vec![],
                    };

                    Ok(LoaderPayload::new(my_resource))
                }
                Err(err) => {
                    println!("Not Loaded! {}", err);
                    Err(LoadError::new("Failed to load resource"))
                }
            }
        })
    }
}
