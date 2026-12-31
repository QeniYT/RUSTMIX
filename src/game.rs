#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Ready,
    Playing,
    Over,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    #[default]
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub x: u8,
    pub y: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Pipe {
    pub x: f32,
    pub gap_y: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FlappySnapshot {
    pub phase: Phase,
    pub bird_y: f32,
    pub pipes: [Pipe; 2],
    pub score: u32,
}

pub const SNAKE_WIDTH: u8 = 29;
pub const SNAKE_HEIGHT: u8 = 6;
const SNAKE_CELLS: usize = SNAKE_WIDTH as usize * SNAKE_HEIGHT as usize;

#[derive(Clone, Copy, Debug)]
pub struct SnakeSnapshot {
    pub phase: Phase,
    pub segments: [Cell; SNAKE_CELLS],
    pub len: usize,
    pub food: Cell,
    pub score: u32,
    pub direction: Direction,
    pub won: bool,
}

impl Default for SnakeSnapshot {
    fn default() -> Self {
        let mut segments = [Cell { x: 14, y: 3 }; SNAKE_CELLS];
        segments[1] = Cell { x: 13, y: 3 };
        segments[2] = Cell { x: 12, y: 3 };
        Self {
            phase: Phase::Ready,
            segments,
            len: 3,
            food: Cell { x: 20, y: 3 },
            score: 0,
            direction: Direction::Right,
            won: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Snapshot {
    pub phase: Phase,
    pub height: f32,
    pub obstacles: [f32; 2],
    pub score: u32,
    pub flappy: FlappySnapshot,
    pub snake: SnakeSnapshot,
}

pub struct Game {
    state: Snapshot,
    velocity: f32,
    distance: f32,
    next_gap: f32,
    speed: f32,
    flappy: Flappy,
    snake: Snake,
}

struct Flappy {
    state: FlappySnapshot,
    velocity: f32,
    speed: f32,
    scored: [bool; 2],
    next_gap_y: f32,
}

struct Snake {
    state: SnakeSnapshot,
    move_timer: f32,
    rng: u32,
}

impl Default for Flappy {
    fn default() -> Self {
        Self {
            state: FlappySnapshot {
                phase: Phase::Ready,
                bird_y: 29.,
                pipes: [
                    Pipe {
                        x: 242.,
                        gap_y: 26.,
                    },
                    Pipe {
                        x: 366.,
                        gap_y: 41.,
                    },
                ],
                score: 0,
            },
            velocity: 0.,
            speed: 73.,
            scored: [false; 2],
            next_gap_y: 33.,
        }
    }
}

impl Default for Snake {
    fn default() -> Self {
        Self {
            state: SnakeSnapshot::default(),
            move_timer: 0.,
            rng: 0x6d2b_79f5,
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Self {
            state: Snapshot {
                obstacles: [230., 380.],
                ..Snapshot::default()
            },
            velocity: 0.,
            distance: 0.,
            next_gap: 145.,
            speed: 78.,
            flappy: Flappy::default(),
            snake: Snake::default(),
        }
    }
}

impl Game {
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            flappy: self.flappy.state,
            snake: self.snake.state,
            ..self.state
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn up(&mut self, start: bool) {
        if self.state.phase != Phase::Playing {
            if !start {
                return;
            }
            self.reset_runner();
            self.state.phase = Phase::Playing;
        }
        if self.state.height <= 0.01 {
            self.velocity = 138.;
        }
    }

    pub fn down(&mut self) {
        if self.state.phase == Phase::Playing && self.state.height > 0. {
            self.velocity = -180.;
        }
    }

    pub fn flap(&mut self) {
        if self.flappy.state.phase != Phase::Playing {
            self.flappy = Flappy::default();
            self.flappy.state.phase = Phase::Playing;
        }
        self.flappy.velocity = -68.;
    }

    pub fn snake_turn(&mut self, direction: Direction) {
        if self.snake.state.phase != Phase::Playing {
            self.snake = Snake::default();
            let (dx, dy) = direction_delta(direction);
            let head = Cell { x: 14, y: 3 };
            self.snake.state.segments[0] = head;
            for i in 1..self.snake.state.len {
                self.snake.state.segments[i] = Cell {
                    x: (head.x as i32 - dx * i as i32) as u8,
                    y: (head.y as i32 - dy * i as i32) as u8,
                };
            }
            self.snake.state.direction = direction;
            self.snake.state.phase = Phase::Playing;
            self.snake.place_food();
            return;
        }
        let (dx, dy) = direction_delta(direction);
        let (old_dx, old_dy) = direction_delta(self.snake.state.direction);
        if self.snake.state.len > 1 && (dx, dy) == (-old_dx, -old_dy) {
            return;
        }
        self.snake.state.direction = direction;
    }

    #[cfg(test)]
    pub fn tick(&mut self, dt: f32) {
        self.tick_runner(dt);
    }

    pub fn tick_mode(&mut self, dt: f32, mode: u8) {
        match mode {
            1 => self.flappy.tick(dt),
            2 => self.snake.tick(dt),
            5 => self.tick_runner(dt),
            _ => {}
        }
    }

    fn reset_runner(&mut self) {
        self.state.phase = Phase::Ready;
        self.state.height = 0.;
        self.state.obstacles = [230., 380.];
        self.state.score = 0;
        self.velocity = 0.;
        self.distance = 0.;
        self.next_gap = 145.;
        self.speed = 78.;
    }

    fn tick_runner(&mut self, dt: f32) {
        if self.state.phase != Phase::Playing {
            return;
        }
        let dt = dt.clamp(0., 0.05);
        self.velocity -= 420. * dt;
        self.state.height = (self.state.height + self.velocity * dt).max(0.);
        if self.state.height == 0. {
            self.velocity = 0.;
        }
        self.speed = (78. + self.state.score as f32 * 0.035).min(118.);
        self.distance += self.speed * dt;
        self.state.score = (self.distance / 10.) as u32;
        for x in &mut self.state.obstacles {
            *x -= self.speed * dt;
        }
        for i in 0..2 {
            if self.state.obstacles[i] < -12. {
                let other = self.state.obstacles[1 - i];
                self.state.obstacles[i] = other + self.next_gap;
                self.next_gap = if self.next_gap > 132. { 120. } else { 144. };
            }
        }
        if self
            .state
            .obstacles
            .iter()
            .any(|&x| x < 43. && x + 8. > 30. && self.state.height < 11.)
        {
            self.state.phase = Phase::Over;
        }
    }
}

impl Flappy {
    fn tick(&mut self, dt: f32) {
        if self.state.phase != Phase::Playing {
            return;
        }
        let dt = dt.clamp(0., 0.05);
        self.velocity = (self.velocity + 205. * dt).min(118.);
        self.state.bird_y += self.velocity * dt;
        self.speed = (73. + self.state.score as f32 * 0.8).min(108.);
        for i in 0..2 {
            let old_x = self.state.pipes[i].x;
            self.state.pipes[i].x -= self.speed * dt;
            if !self.scored[i] && old_x + 13. >= 45. && self.state.pipes[i].x + 13. < 45. {
                self.state.score += 1;
                self.scored[i] = true;
            }
            if self.state.pipes[i].x < -14. {
                let other = self.state.pipes[1 - i].x;
                self.state.pipes[i].x = other + 126.;
                self.state.pipes[i].gap_y = self.next_gap_y;
                self.next_gap_y = if self.next_gap_y > 36. { 23. } else { 42. };
                self.scored[i] = false;
            }
        }
        if self.state.bird_y < 6. || self.state.bird_y > 57. {
            self.state.phase = Phase::Over;
        }
        for pipe in self.state.pipes {
            if pipe.x < 52. && pipe.x + 13. > 39. {
                let gap_top = pipe.gap_y - 13.;
                let gap_bottom = pipe.gap_y + 13.;
                if self.state.bird_y < gap_top || self.state.bird_y > gap_bottom {
                    self.state.phase = Phase::Over;
                }
            }
        }
    }
}

fn direction_delta(direction: Direction) -> (i32, i32) {
    match direction {
        Direction::Up => (0, -1),
        Direction::Down => (0, 1),
        Direction::Left => (-1, 0),
        Direction::Right => (1, 0),
    }
}

impl Snake {
    fn next_random(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x.max(1);
        self.rng
    }

    fn place_food(&mut self) {
        for _ in 0..SNAKE_CELLS {
            let n = self.next_random();
            let food = Cell {
                x: (n % SNAKE_WIDTH as u32) as u8,
                y: ((n >> 8) % SNAKE_HEIGHT as u32) as u8,
            };
            if !self.state.segments[..self.state.len].contains(&food) {
                self.state.food = food;
                return;
            }
        }
        self.state.phase = Phase::Over;
        self.state.won = true;
    }

    fn step(&mut self) {
        let head = self.state.segments[0];
        let (dx, dy) = direction_delta(self.state.direction);
        let nx = head.x as i32 + dx;
        let ny = head.y as i32 + dy;
        if nx < 0 || ny < 0 || nx >= SNAKE_WIDTH as i32 || ny >= SNAKE_HEIGHT as i32 {
            self.state.phase = Phase::Over;
            return;
        }
        let next = Cell {
            x: nx as u8,
            y: ny as u8,
        };
        let eating = next == self.state.food;
        let collision_len = self.state.len - usize::from(!eating);
        if self.state.segments[..collision_len].contains(&next) {
            self.state.phase = Phase::Over;
            return;
        }
        if eating {
            self.state.len += 1;
            self.state.score += 1;
        }
        for i in (1..self.state.len).rev() {
            self.state.segments[i] = self.state.segments[i - 1];
        }
        self.state.segments[0] = next;
        if eating {
            if self.state.len == SNAKE_CELLS {
                self.state.phase = Phase::Over;
                self.state.won = true;
            } else {
                self.place_food();
            }
        }
    }

    fn tick(&mut self, dt: f32) {
        if self.state.phase != Phase::Playing {
            return;
        }
        self.move_timer += dt.clamp(0., 0.05);
        while self.move_timer >= 0.145 && self.state.phase == Phase::Playing {
            self.move_timer -= 0.145;
            self.step();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runner_starts_jumps_and_restarts() {
        let mut game = Game::default();
        game.up(false);
        assert_eq!(game.snapshot().phase, Phase::Ready);
        game.up(true);
        game.tick(0.03);
        assert_eq!(game.snapshot().phase, Phase::Playing);
        assert!(game.snapshot().height > 0.);
        game.down();
        for _ in 0..10 {
            game.tick(0.03);
        }
        assert_eq!(game.snapshot().height, 0.);
        for _ in 0..120 {
            game.tick(0.03);
        }
        assert_eq!(game.snapshot().phase, Phase::Over);
        game.up(true);
        assert_eq!(game.snapshot().phase, Phase::Playing);
    }
}
