use glifo::project::*;
use std::path::Path;
#[test]
fn keys_loop_and_export_preserves_preview() {
    let mut l = Layer {
        kind: Kind::Drawing,
        source: "#".into(),
        color: 0xff8844,
        ..Default::default()
    };
    l.set_key(
        500,
        Pose {
            x: 40,
            ..Default::default()
        },
    );
    assert_eq!(l.at(750, 1000).x, 20);
    let mut c = Composition::default();
    c.load(
        Path::new("."),
        Project {
            duration_ms: 1000,
            layers: vec![l],
            ..Default::default()
        },
    )
    .unwrap();
    let clip = c.bake().unwrap();
    assert_eq!((clip.count(), clip.duration()), (30, 1000));
    let mut grid = vec![];
    c.render(1500, &mut grid);
    assert_eq!(grid[60 * WIDTH + 200], 0x23ff8844);
    assert_eq!(grid, clip.words(15).unwrap());
}
#[test]
fn transparent_spaces_and_static_export() {
    let l = Layer {
        kind: Kind::Drawing,
        source: "@@@".into(),
        ..Default::default()
    };
    let top = Layer {
        source: " # ".into(),
        color: 0xff0000,
        ..l.clone()
    };
    let mut c = Composition::default();
    c.load(
        Path::new("."),
        Project {
            layers: vec![l, top],
            ..Default::default()
        },
    )
    .unwrap();
    let clip = c.bake().unwrap();
    assert_eq!(clip.count(), 1);
    assert_eq!(
        &clip.words(0).unwrap()[60 * WIDTH + 159..][..3],
        &[0x40ffffff, 0x23ff0000, 0x40ffffff]
    );
}
#[test]
fn reject_unsafe_sources_and_unbounded_layers() {
    for n in [
        "../a.glifo",
        "..\\a.glifo",
        "C:b.glifo",
        "NUL.glifo",
        "file.ads:clip.glifo",
    ] {
        assert!(local_file(Path::new("."), n).is_err());
    }
    let p = Project {
        layers: vec![Layer::default(); 13],
        ..Default::default()
    };
    assert!(p.validate().is_err());
}
#[test]
fn export_honors_variable_frame_delays() {
    let dir = std::env::temp_dir();
    let name = format!("test-{}-variable.glifo", std::process::id());
    let mut source = glifo::clip::Clip::new(1, 1).unwrap();
    let delays = [40, 30, 30];
    for (i, ms) in delays.into_iter().enumerate() {
        source.push(ms, &[0x23000000 + i as u32]).unwrap()
    }
    source.save(&dir.join(&name)).unwrap();
    let mut c = Composition::default();
    c.load(
        &dir,
        Project {
            duration_ms: 100,
            layers: vec![Layer {
                kind: Kind::Clip,
                source: name.clone(),
                ..Default::default()
            }],
            ..Default::default()
        },
    )
    .unwrap();
    std::fs::remove_file(dir.join(name)).unwrap();
    let clip = c.bake().unwrap();
    assert_eq!(clip.count(), 3);
    for (i, delay) in delays.into_iter().enumerate() {
        assert_eq!(clip.delay(i), delay);
        assert_eq!(
            clip.words(i).unwrap()[60 * WIDTH + 160],
            0x23000000 + i as u32
        )
    }
}
