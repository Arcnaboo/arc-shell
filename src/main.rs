use arc_core::Agent;

struct ShellAgent;

impl Agent for ShellAgent {
    fn name(&self) -> &str {
        "Arc Shell"
    }

    fn process_intent(&self, intent: &str) -> String {
        format!("Processing intent: '{}'. (AI response logic goes here)", intent)
    }
}

fn main() {
    let agent = ShellAgent;
    println!("--- {} ---", agent.name());
    println!("Type your intent below:");
    
    // Placeholder for interactive loop
    let sample_intent = "Open my workspace and start the terminal";
    println!("User: {}", sample_intent);
    println!("Arc: {}", agent.process_intent(sample_intent));
}
