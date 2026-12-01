use studio_core::audio::*;
use std::io::Cursor;
#[test] fn bypass() { let mut p=Processor::new(Effects::default()).unwrap(); assert_eq!(p.tick([0.3,-0.4]),[0.3,-0.4]); }
#[test] fn gain() { let mut p=Processor::new(Effects{gain_db:6.0,..Default::default()}).unwrap(); assert!((p.tick([0.25,0.25])[0]-0.4988).abs()<0.001); }
#[test] fn invalid_config() { assert!(Processor::new(Effects{gain_db:f32::NAN,..Default::default()}).is_err()); assert!(Processor::new(Effects{eq:Some(EqBand{hz:30000.0,q:1.0,gain_db:2.0}),..Default::default()}).is_err()); }
#[test] fn finite() { let mut p=Processor::new(Effects::default()).unwrap(); assert_eq!(p.tick([f32::NAN,f32::INFINITY]),[0.0,0.0]); }
#[test] fn gate_quiet() { let mut p=Processor::new(Effects{gate:true,..Default::default()}).unwrap(); for _ in 0..RATE {p.tick([0.001;2]);} assert!(p.tick([0.001;2])[0]<0.00001); }
#[test] fn compressor_reduces() { let mut p=Processor::new(Effects{compressor:true,..Default::default()}).unwrap(); for _ in 0..RATE { p.tick([0.8;2]); } assert!(p.tick([0.8;2])[0]<0.3); }
#[test] fn eq_boosts_center() { let mut p=Processor::new(Effects{eq:Some(EqBand{hz:1000.0,q:1.0,gain_db:6.0}),..Default::default()}).unwrap(); let mut peak=0.0_f32; for i in 0..RATE { let x=0.1*(std::f32::consts::TAU*i as f32/48.0).sin(); let y=p.tick([x,x])[0]; if i>RATE/2 {peak=peak.max(y.abs());} } assert!((peak-0.1995).abs()<0.005); }
#[test] fn linked_limit() { let y=limit_stereo([2.0,-1.0],0.9); assert!((y[0]-0.9).abs()<1e-6 && (y[1]+0.45).abs()<1e-6); }
#[test] fn wav_header() { let mut w=WavWriter::new(Cursor::new(Vec::new())).unwrap(); w.write_pcm(&[0;8]).unwrap(); let b=w.finish().unwrap().into_inner(); assert_eq!(b.len(),88); assert_eq!(&b[0..4],b"RIFF"); assert_eq!(&b[4..8],&80u32.to_le_bytes()); assert_eq!(&b[60..64],&48000u32.to_le_bytes()); assert_eq!(&b[76..80],&8u32.to_le_bytes()); }
#[test] fn rejects_unaligned_wav() { let mut w=WavWriter::new(Cursor::new(Vec::new())).unwrap(); assert!(w.write_pcm(&[0;3]).is_err()); }

#[test] fn queue_drops_stale_not_recent() {
    let mut q = (0..10).map(|v| [v as f32;2]).collect();
    let mut out = [[0.0;2];3];
    assert_eq!(drain_audio(&mut q,&mut out,2),(5,0));
    assert_eq!(out,[[5.0;2],[6.0;2],[7.0;2]]);
    assert_eq!(q.len(),2);
}
#[test] fn queue_reports_silence() {
    let mut q = std::collections::VecDeque::from([[1.0;2]]);
    let mut out = [[9.0;2];3];
    assert_eq!(drain_audio(&mut q,&mut out,2),(0,2));
    assert_eq!(out,[[1.0;2],[0.0;2],[0.0;2]]);
}
