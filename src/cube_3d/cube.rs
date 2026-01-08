use micromath::F32Ext;
use embedded_graphics::{
    primitives::{Line, PrimitiveStyleBuilder},
    pixelcolor::BinaryColor,
    prelude::*,
    Drawable,
};

// size of the cube
const SIZE: f32 = 20.0;
const CENTER_X: i32 = 64;
const CENTER_Y: i32 = 32;
// smooth coef
const ALPHA: f32 = 0.15; 


#[derive(Clone, Copy)]
struct Point3D {
    x: f32,
    y: f32,
    z: f32,
}

impl Point3D {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    fn rotate_x(&mut self, angle: f32) {
        let old_y = self.y;
        let old_z = self.z;
        self.y = old_y * angle.cos() - old_z * angle.sin();
        self.z = old_y * angle.sin() + old_z * angle.cos();
    }

    fn rotate_y(&mut self, angle: f32) {
        let old_x = self.x;
        let old_z = self.z;
        self.x = old_x * angle.cos() - old_z * angle.sin();
        self.z = old_x * angle.sin() + old_z * angle.cos();
    }
    
    fn rotate_z(&mut self, angle: f32) {
        let old_x = self.x;
        let old_y = self.y;
        self.x = old_x * angle.cos() - old_y * angle.sin();
        self.y = old_x * angle.sin() + old_y * angle.cos();
    }
}

pub struct Cube3D {
    base_points: [Point3D; 8],
    edges: [(usize, usize); 12],
    filtered_x: f32,
    filtered_y: f32,
}

impl Cube3D {
    pub fn new() -> Self {
        let base_points = [
            Point3D::new(-SIZE, -SIZE, -SIZE), // 0
            Point3D::new( SIZE, -SIZE, -SIZE), // 1
            Point3D::new( SIZE,  SIZE, -SIZE), // 2
            Point3D::new(-SIZE,  SIZE, -SIZE), // 3
            Point3D::new(-SIZE, -SIZE,  SIZE), // 4
            Point3D::new( SIZE, -SIZE,  SIZE), // 5
            Point3D::new( SIZE,  SIZE,  SIZE), // 6
            Point3D::new(-SIZE,  SIZE,  SIZE), // 7
        ];

        let edges = [
            (0,1), (1,2), (2,3), (3,0), // back plate
            (4,5), (5,6), (6,7), (7,4), // front plate
            (0,4), (1,5), (2,6), (3,7)  // link between both plates
        ];

        Self {
            base_points,
            edges,
            filtered_x: 0.0,
            filtered_y: 0.0,
        }
    }

    fn smooth_values(&mut self, raw_x: i16, raw_y: i16) -> (f32, f32) {
        self.filtered_x = (ALPHA * raw_x as f32) + ((1.0 - ALPHA) * self.filtered_x);
        self.filtered_y = (ALPHA * raw_y as f32) + ((1.0 - ALPHA) * self.filtered_y);
        (self.filtered_x, self.filtered_y)
    }

    fn calculate_rotation_angles(&self, filtered_x: f32, filtered_y: f32) -> (f32, f32, f32) {
        let angle_x = filtered_y / 5000.0;
        let angle_y = filtered_x / 5000.0;
        let angle_z = 0.0; // Peut être ajouté plus tard
        (angle_x, angle_y, angle_z)
    }

    fn transform_points(&self, angle_x: f32, angle_y: f32, angle_z: f32) -> [Point3D; 8] {
        let mut projected_points = self.base_points;

        for point in &mut projected_points {
            point.rotate_x(angle_x);
            point.rotate_y(angle_y);
            point.rotate_z(angle_z);
        }

        projected_points
    }

    pub fn render<D>(&mut self, display: &mut D, raw_x: i16, raw_y: i16)
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        let (filtered_x, filtered_y) = self.smooth_values(raw_x, raw_y);

        let (angle_x, angle_y, angle_z) = self.calculate_rotation_angles(filtered_x, filtered_y);

        let projected_points = self.transform_points(angle_x, angle_y, angle_z);

        let line_style = PrimitiveStyleBuilder::new()
            .stroke_color(BinaryColor::On)
            .stroke_width(1)
            .build();

        for (start_idx, end_idx) in self.edges.iter() {
            let p1 = projected_points[*start_idx];
            let p2 = projected_points[*end_idx];

            let x1 = (p1.x as i32) + CENTER_X;
            let y1 = (p1.y as i32) + CENTER_Y;
            let x2 = (p2.x as i32) + CENTER_X;
            let y2 = (p2.y as i32) + CENTER_Y;

            Line::new(Point::new(x1, y1), Point::new(x2, y2))
                .into_styled(line_style)
                .draw(display)
                .ok();
        }
    }
}