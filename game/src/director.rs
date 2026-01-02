
use std::collections::BTreeMap;


/// Represents the current state of the game director.
pub enum DirectorState {
    Playing,
    Paused,
}

/// Represents different types of player attention that the director can observe.
pub enum TotalAttention {
    
    DefinitelyNotAttentive,
    LikelyNotAttentive { likeliness_score: f32 },

    Indeterminate,

    LikelyAttentive { likeliness_score: f32 },
    DefinatelyAttentive,

}

pub struct Director {
    state: DirectorState,
    pub parameters: Parameters,
    pub total_attention: TotalAttention,
    pub distractions: BTreeMap<Did, Distraction>
}

pub struct Parameters {

    focus_multiplier: f32,
    distractions_multiplier: f32,

    process_check_interval_seconds: f32,
    network_check_interval_seconds: f32,
    process_steal_factor: f32,
    network_steal_factor: f32,

    focus_loss_threshold_seconds: f32,
    focus_gain_threshold_seconds: f32,
    focus_factor: f32,

    alt_tab_leave_threshold_seconds: f32,
    alt_tab_enter_threshold_seconds: f32,
    alt_tab_factor: f32,

    window_manipulation_threshold_seconds: f32,
    window_manipulation_factor: f32,

    mouse_enter_window_threshold_seconds: f32,
    mouse_leave_window_threshold_seconds: f32,
    mouse_factor: f32,

    fullscreen_threshold_seconds: f32,
    fullscreen_factor: f32,

}

type Did = u32;

pub struct Distraction {
    pub distraction_type: DistractionType,
    pub intensity: f32,
    pub last_updated: f32,
}
pub enum DistractionType {
    NetworkActivity(distractions::NetworkSources),
    ProcessActivity(distractions::ProcessSources),
}

mod distractions {
    
    pub struct ProcessSources {
        
        name: Option<String>,
        
        by_keyword: Option<String>,
        
        impact: f32,

        observation: Option<Vec<String>>,

    }

    pub struct NetworkSources {
        by_domain: Option<String>,
        impact: f32,
    }

}
