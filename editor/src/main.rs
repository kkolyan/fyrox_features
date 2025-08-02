//! Editor with your game connected to it as a plugin.
use fyrox_features::my_resource::CustomResource;
use fyroxed_base::plugins::inspector::editors::resource::ResourceFieldPropertyEditorDefinition;
use fyroxed_base::plugins::inspector::InspectorPlugin;
use fyroxed_base::{fyrox::core::log::Log, fyrox::event_loop::EventLoop, Editor, StartupData};

fn main() {
    Log::set_file_name("fyrox_features.log");

    let event_loop = EventLoop::new().unwrap();
    let mut editor = Editor::new(Some(StartupData {
        working_directory: Default::default(),
        scenes: vec!["data/scene.rgs".into()],
    }));

    editor
        .plugins
        .get::<InspectorPlugin>()
        .property_editors
        .insert(
            ResourceFieldPropertyEditorDefinition::<CustomResource>::new(
                editor.message_sender.clone(),
            ),
        );

    // Dynamic linking with hot reloading.
    #[cfg(feature = "dylib")]
    {
        #[cfg(target_os = "windows")]
        let file_name = "game_dylib.dll";
        #[cfg(target_os = "linux")]
        let file_name = "libgame_dylib.so";
        #[cfg(target_os = "macos")]
        let file_name = "libgame_dylib.dylib";
        editor.add_dynamic_plugin(file_name, true, true).unwrap();
    }

    // Static linking.
    #[cfg(not(feature = "dylib"))]
    {
        use fyrox_features::Game;
        editor.add_game_plugin(Game::default());
    }

    editor.run(event_loop)
}
