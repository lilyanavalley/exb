
//! Executor with your game connected to it as a plugin.

use fyrox::engine::executor::Executor;
use fyrox::core::log::Log;
use tracing::{ instrument, trace};
#[cfg(feature = "tracy")]
use tracing_tracy::TracyLayer;
use tracing_subscriber::prelude::*;


#[instrument]
fn main() {

    Log::set_file_name("exb.log");

    #[cfg(not(feature = "tracy"))]
    {
        let _tracing = tracing::subscriber::set_global_default(
            tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer()),
        ).expect("Failed to set global default subscriber");
        trace!("Tracy profiling is disabled.");
    }
    #[cfg(feature = "tracy")]
    {
    
        let _tracing = tracing::subscriber::set_global_default(
            tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer())
            .with(TracyLayer::default()),
        ).expect("Failed to set global default subscriber");
        
    }

    let mut executor = Executor::new();
   
    // Dynamic linking with hot reloading.
    #[cfg(feature = "dylib")]
    {
        #[cfg(target_os = "windows")]
        let file_name = "game_dylib.dll";
        #[cfg(target_os = "linux")]
        let file_name = "libgame_dylib.so";
        #[cfg(target_os = "macos")]
        let file_name = "libgame_dylib.dylib";
        executor.add_dynamic_plugin(file_name, true, true).unwrap();
    }

    // Static linking.
    #[cfg(not(feature = "dylib"))]
    {
        use exb::Game;
        executor.add_plugin(Game::default());
    }  
   
    executor.run()
}
