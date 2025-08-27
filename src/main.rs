use macroquad::prelude::*;

// A single particle's state
struct Particle {
    pos: Vec2,
    vel: Vec2,
    color: Color,
    lifetime: f32,
    initial_lifetime: f32,
}

impl Particle {
    // A function to check if the particle should still be active
    fn is_alive(&self) -> bool {
        self.lifetime > 0.0
    }
}

// The manager for all particles
struct ParticleSystem {
    particles: Vec<Particle>,
    emitter_pos: Vec2,
}

impl ParticleSystem {
    // Creates a new, empty particle system
    fn new() -> Self {
        Self {
            particles: Vec::new(),
            emitter_pos: Vec2::ZERO,
        }
    }

    // This is the core logic function, called every frame
    fn update(&mut self, dt: f32) {
        // Define a constant for gravity
        const GRAVITY: Vec2 = vec2(0.0, 250.0);

        // Update each particle
        for p in self.particles.iter_mut() {
            // Apply gravity to velocity
            p.vel += GRAVITY * dt;
            // Apply velocity to position
            p.pos += p.vel * dt;
            // Decrease lifetime
            p.lifetime -= dt;
            
            // Fade the particle's alpha (transparency) as it gets older
            p.color.a = (p.lifetime / p.initial_lifetime).max(0.0);
        }

        // Remove dead particles.
        self.particles.retain(|p| p.is_alive());
    }
    
    // Creates new particles at the emitter's position
    fn emit(&mut self, amount: i32) {
        for _ in 0..amount {
            // Give particles a random upward velocity
            let angle: f32= rand::gen_range(-2.0, -1.14); // Roughly upward cone
            let speed: f32 = rand::gen_range(150.0, 300.0);
            let velocity = Vec2::new(angle.cos() * speed, angle.sin() * speed);
            
            // Give particles a random lifetime
            let lifetime = rand::gen_range(1.0, 3.5);

            self.particles.push(Particle {
                pos: self.emitter_pos,
                vel: velocity,
                // Pick a random fire-like color
                color: Color::new(1.0, rand::gen_range(0.2, 0.8), 0.1, 1.0),
                lifetime,
                initial_lifetime: lifetime,
            });
        }
    }

    // Draws all living particles to the screen
    fn draw(&self) {
        for p in &self.particles {
            draw_circle(p.pos.x, p.pos.y, 3.0, p.color);
        }
    }
}


#[macroquad::main("Particle System")]
async fn main() {
    let mut particle_system = ParticleSystem::new();

    loop {
        // Get the time since the last frame for frame-rate independent physics
        let dt = get_frame_time();

        // Update the emitter position to follow the mouse
        let (mouse_x, mouse_y) = mouse_position();
        particle_system.emitter_pos = vec2(mouse_x, mouse_y);
        
        // Emit a few particles every frame
        particle_system.emit(5);

        // Run the simulation step
        particle_system.update(dt);
        
        // ---- Drawing ----
        clear_background(BLACK);
        particle_system.draw();
        
        // Display some helpful text
        draw_text(
            &format!("Particles: {}", particle_system.particles.len()),
            10.0,
            20.0,
            24.0,
            WHITE,
        );
        draw_text("Move mouse to change emitter position", 10.0, 45.0, 24.0, WHITE);
        
        next_frame().await
    }
}