use crate::model::project::{CircuitProject, PROJECT_SCHEMA_VERSION};
use crate::model::spline::{
    auto_smooth_closed_handles, BarrierPoint, BarrierWallType, BezierHandle, HandleMode,
    HillPoint, RunoffSurface, TrackNode, Vec2D,
};

fn node(x: f32, z: f32, y: f32, width: f32, banking_pct: f32) -> TrackNode {
    TrackNode {
        x,
        z,
        y,
        width,
        banking_pct,
        in_h: BezierHandle::default(),
        out_h: BezierHandle::default(),
        h_mode: HandleMode::Smooth,
    }
}

fn build_default_offset_rings(
    nodes: &[TrackNode],
) -> (Vec<BarrierPoint>, Vec<BarrierPoint>, Vec<HillPoint>) {
    let n = nodes.len();
    let mut inner = Vec::with_capacity(n);
    let mut outer = Vec::with_capacity(n);
    let mut hills = Vec::with_capacity(n);

    for i in 0..n {
        let prev = Vec2D::new(nodes[(i + n - 1) % n].x, nodes[(i + n - 1) % n].z);
        let curr = Vec2D::new(nodes[i].x, nodes[i].z);
        let next = Vec2D::new(nodes[(i + 1) % n].x, nodes[(i + 1) % n].z);
        let tangent = next.sub(prev).normalized();
        // Right-hand outward normal in XZ plane
        let right = Vec2D::new(-tangent.z, tangent.x);

        let inner_pos = curr.add(right.scale(-26.0));
        let outer_pos = curr.add(right.scale(34.0));
        let hill_pos = curr.add(right.scale(72.0));

        inner.push(BarrierPoint {
            x: inner_pos.x,
            z: inner_pos.z,
            in_h: BezierHandle::default(),
            out_h: BezierHandle::default(),
            h_mode: HandleMode::Smooth,
            straight: false,
            surface: RunoffSurface::GrassVerge,
            tarmac_apron_m: 6.0,
            wall_type: BarrierWallType::Armco,
        });
        outer.push(BarrierPoint {
            x: outer_pos.x,
            z: outer_pos.z,
            in_h: BezierHandle::default(),
            out_h: BezierHandle::default(),
            h_mode: HandleMode::Smooth,
            straight: false,
            surface: RunoffSurface::TarmacApronGravel,
            tarmac_apron_m: 7.0,
            wall_type: BarrierWallType::ArmcoTire2Row,
        });
        hills.push(HillPoint {
            x: hill_pos.x,
            z: hill_pos.z,
            slope_deg: 18.0,
            in_h: BezierHandle::default(),
            out_h: BezierHandle::default(),
            h_mode: HandleMode::Smooth,
        });
    }

    auto_smooth_closed_handles(
        &mut inner,
        0.28,
        |p| Vec2D::new(p.x, p.z),
        |p, ih, oh| {
            p.in_h = ih;
            p.out_h = oh;
        },
    );
    auto_smooth_closed_handles(
        &mut outer,
        0.28,
        |p| Vec2D::new(p.x, p.z),
        |p, ih, oh| {
            p.in_h = ih;
            p.out_h = oh;
        },
    );
    auto_smooth_closed_handles(
        &mut hills,
        0.28,
        |p| Vec2D::new(p.x, p.z),
        |p, ih, oh| {
            p.in_h = ih;
            p.out_h = oh;
        },
    );

    (inner, outer, hills)
}

fn finalize_preset(name: &str, mut nodes: Vec<TrackNode>) -> CircuitProject {
    auto_smooth_closed_handles(
        &mut nodes,
        0.28,
        |p| Vec2D::new(p.x, p.z),
        |p, ih, oh| {
            p.in_h = ih;
            p.out_h = oh;
        },
    );
    let (inner_barriers, outer_barriers, outer_hills) = build_default_offset_rings(&nodes);
    CircuitProject {
        schema_version: PROJECT_SCHEMA_VERSION,
        name: name.to_string(),
        track_nodes: nodes,
        inner_barriers,
        outer_barriers,
        outer_hills,
        kerbs: Vec::new(), // Strictly manual kerbs
        elevation_smooth_sigma: 6.0,
        include_colonly: true,
    }
}

pub fn preset_fim_motorcycle_gp() -> CircuitProject {
    let nodes = vec![
        node(0.0, 0.0, 0.0, 12.0, 0.0),
        node(0.0, -340.0, 2.0, 12.0, 2.5),
        node(140.0, -470.0, 8.0, 12.0, 3.5),
        node(340.0, -420.0, 11.0, 12.0, 3.0),
        node(420.0, -220.0, 6.0, 12.0, 2.5),
        node(270.0, -110.0, 4.0, 12.0, 3.0),
        node(360.0, 120.0, 9.0, 12.0, 4.0),
        node(190.0, 290.0, 5.0, 12.0, 3.0),
        node(15.0, 210.0, 1.0, 12.0, 1.5),
    ];
    finalize_preset("FIM Motorcycle GP", nodes)
}

pub fn preset_figure8_overpass() -> CircuitProject {
    let nodes = vec![
        node(0.0, 0.0, 0.0, 12.0, 0.0),
        node(0.0, -280.0, 0.0, 12.0, 2.0),
        node(190.0, -340.0, 3.0, 12.0, 3.5),
        node(230.0, -140.0, 7.2, 12.0, 2.0), // Upper bridge pass (>= 5.5m clearance)
        node(-180.0, -140.0, 7.2, 12.0, 2.0),
        node(-240.0, 60.0, 3.0, 12.0, 3.5),
        node(-90.0, 220.0, 0.5, 12.0, 2.5),
        node(0.0, 140.0, 0.0, 12.0, 0.5),
    ];
    finalize_preset("Figure-8 Overpass", nodes)
}

pub fn preset_technical_club() -> CircuitProject {
    let nodes = vec![
        node(0.0, 0.0, 0.0, 11.0, 0.0),
        node(0.0, -270.0, 1.5, 11.0, 2.0),
        node(110.0, -320.0, 4.5, 11.0, 3.0),
        node(160.0, -190.0, 6.0, 11.0, 3.5),
        node(260.0, -150.0, 4.0, 11.0, 3.0),
        node(230.0, 40.0, 2.0, 11.0, 2.5),
        node(110.0, 110.0, 1.0, 11.0, 2.0),
        node(10.0, 160.0, 0.0, 11.0, 1.0),
    ];
    finalize_preset("Technical Club", nodes)
}
