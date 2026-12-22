use super::{Header, frame_px};

/// A header whose frame is 25 by 12.5 millimetres from (5, 2.5), on a device of the size given in pixels and millimetres.
fn header(device: [f64; 2], millimeters: [f64; 2]) -> Header {
    Header { bounds: [0.0; 4], frame: [500.0, 250.0, 3_000.0, 1_500.0], device, millimeters, handles: 0, next: 88 }
}

#[test]
fn a_device_of_0_millimetres_on_an_axis_gives_no_frame() {
    // Kani's counterexample: 0 pixels over 0 millimetres on an axis was 0 over 0, a NaN, and the frame no number on that axis.
    for (device, millimeters) in
        [([0.0, 0.0], [0.0, 0.0]), ([0.0, 768.0], [0.0, 192.0]), ([1_024.0, 0.0], [256.0, 0.0]), ([1_024.0, 768.0], [256.0, 0.0])]
    {
        assert!(frame_px(&header(device, millimeters)).is_none(), "{device:?} {millimeters:?}");
    }
    // 1 024 by 768 pixels over 256 by 192 millimetres: 4 pixels a millimetre, as before.
    assert_eq!(frame_px(&header([1_024.0, 768.0], [256.0, 192.0])), Some([20.0, 10.0, 120.0, 60.0]));
    // A frame of no width is no frame.
    assert!(frame_px(&Header { frame: [500.0, 250.0, 500.0, 1_500.0], ..header([1_024.0, 768.0], [256.0, 192.0]) }).is_none());
}
