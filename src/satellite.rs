pub struct Satellite {
    pub name: String,
    pub radius: f64,
    pub angular_velocity: f64,
}

impl Satellite {
    pub fn position(&self, t: f64) -> (f64, f64) {
        let angle = self.angular_velocity * t;
        let x = self.radius * angle.cos();
        let y = self.radius * angle.sin();
        (x, y)
    }
}
