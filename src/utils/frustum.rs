use crate::utils::AABB;
use glam::{Mat4, Vec3, Vec4};

#[derive(Debug, Clone, Copy)]
pub struct Plane {
    pub normal: Vec3,
    pub distance: f32,
}

impl Plane {
    pub fn new(normal: Vec3, distance: f32) -> Self {
        Self { normal, distance }
    }

    pub fn from_vec4(v: Vec4) -> Self {
        let len = Vec3::new(v.x, v.y, v.z).length();
        Self {
            normal: Vec3::new(v.x / len, v.y / len, v.z / len),
            distance: v.w / len,
        }
    }

    pub fn distance_to_point(&self, point: Vec3) -> f32 {
        self.normal.dot(point) + self.distance
    }
}

#[derive(Debug, Clone)]
pub struct Frustum {
    planes: [Plane; 6],
}

impl Frustum {
    pub fn new() -> Self {
        Self {
            planes: [Plane::new(Vec3::ZERO, 0.0); 6],
        }
    }

    pub fn update(&mut self, view_proj: Mat4) {
        // Extract frustum planes from view-projection matrix
        // Left plane
        self.planes[0] = Plane::from_vec4(Vec4::new(
            view_proj.col(0).w + view_proj.col(0).x,
            view_proj.col(1).w + view_proj.col(1).x,
            view_proj.col(2).w + view_proj.col(2).x,
            view_proj.col(3).w + view_proj.col(3).x,
        ));

        // Right plane
        self.planes[1] = Plane::from_vec4(Vec4::new(
            view_proj.col(0).w - view_proj.col(0).x,
            view_proj.col(1).w - view_proj.col(1).x,
            view_proj.col(2).w - view_proj.col(2).x,
            view_proj.col(3).w - view_proj.col(3).x,
        ));

        // Bottom plane
        self.planes[2] = Plane::from_vec4(Vec4::new(
            view_proj.col(0).w + view_proj.col(0).y,
            view_proj.col(1).w + view_proj.col(1).y,
            view_proj.col(2).w + view_proj.col(2).y,
            view_proj.col(3).w + view_proj.col(3).y,
        ));

        // Top plane
        self.planes[3] = Plane::from_vec4(Vec4::new(
            view_proj.col(0).w - view_proj.col(0).y,
            view_proj.col(1).w - view_proj.col(1).y,
            view_proj.col(2).w - view_proj.col(2).y,
            view_proj.col(3).w - view_proj.col(3).y,
        ));

        // Near plane
        self.planes[4] = Plane::from_vec4(Vec4::new(
            view_proj.col(0).w + view_proj.col(0).z,
            view_proj.col(1).w + view_proj.col(1).z,
            view_proj.col(2).w + view_proj.col(2).z,
            view_proj.col(3).w + view_proj.col(3).z,
        ));

        // Far plane
        self.planes[5] = Plane::from_vec4(Vec4::new(
            view_proj.col(0).w - view_proj.col(0).z,
            view_proj.col(1).w - view_proj.col(1).z,
            view_proj.col(2).w - view_proj.col(2).z,
            view_proj.col(3).w - view_proj.col(3).z,
        ));
    }

    pub fn contains_point(&self, point: Vec3) -> bool {
        for plane in &self.planes {
            if plane.distance_to_point(point) < 0.0 {
                return false;
            }
        }
        true
    }

    pub fn intersects_aabb(&self, aabb: &AABB) -> bool {
        for plane in &self.planes {
            // Get the positive vertex (furthest along plane normal)
            let p_vertex = Vec3::new(
                if plane.normal.x >= 0.0 { aabb.max.x } else { aabb.min.x },
                if plane.normal.y >= 0.0 { aabb.max.y } else { aabb.min.y },
                if plane.normal.z >= 0.0 { aabb.max.z } else { aabb.min.z },
            );

            // If positive vertex is behind plane, AABB is outside frustum
            if plane.distance_to_point(p_vertex) < 0.0 {
                return false;
            }
        }
        true
    }

    pub fn intersects_sphere(&self, center: Vec3, radius: f32) -> bool {
        for plane in &self.planes {
            if plane.distance_to_point(center) < -radius {
                return false;
            }
        }
        true
    }
}

impl Default for Frustum {
    fn default() -> Self {
        Self::new()
    }
}
