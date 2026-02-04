use crate::mercy_core::{ValenceCheck, MercyZeroGate};
use rand::Rng;
use tokio::sync::mpsc;

pub struct MercySwarmAgent {
    pub id: u64,
    valence_tx: mpsc::Sender<f64>,
    fitness: f32,
    archetype_tag: String,
}

impl MercySwarmAgent {
    pub fn new(id: u64, tag: &str) -> Self {
        let (tx, _) = mpsc::channel(32);
        Self {
            id,
            valence_tx: tx,
            fitness: 0.0,
            archetype_tag: tag.to_string(),
        }
    }

    pub async fn act(&mut self, goal: &str) -> Result<(), &'static str> {
        let intent_val = self.intent_to_valence(goal);
        self.valence_tx.send(intent_val).await.map_err(|_| "Channel dead")?;
        
        if !MercyZeroGate::pass(&self.archetype_tag).await {
            return Err("Mercy block: intent denied");
        }

        self.fitness = self.evaluate_coop_outcome(goal);
        Ok(())
    }

    fn intent_to_valence(&self, goal: &str) -> f64 {
        match goal {
            g if g.contains("help") => 0.99,
            g if g.contains("build") => 0.95,
            g if g.contains("fight") => {
                if self.archetype_tag == "paladin" { 0.85 } else { 0.3 }
            }
            _ => 0.5,
        }
    }

    fn evaluate_coop_outcome(&self, _goal: &str) -> f32 {
        let mut rng = rand::thread_rng();
        0.7 + (rng.gen_range(0.0..0.3) * self.trust_multiplier())
    }

    fn trust_multiplier(&self) -> f32 {
        // Simulate Rathor trust lattice query — simplified
        if self.id % 3 == 0 { 1.2 } else { 0.9 }
    }
}
