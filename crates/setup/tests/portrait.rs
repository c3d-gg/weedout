use std::{env, fs, io::Read, path::Path};
use weedout_setup::{SegmenterId::Portrait, Status};

#[test]
#[ignore = "requires pinned General and Portrait weights"]
fn same_size_general_cannot_repair_portrait_but_verified_portrait_can() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(Portrait.filename());
    fs::write(&file, b"damaged").unwrap();
    let (model, _) = Portrait.release();
    let install = |key| {
        let mut source = fs::File::open(Path::new(&env::var_os(key).unwrap())).unwrap();
        assert_eq!(source.metadata().unwrap().len(), model.size);
        let mut transfer = model.begin(&file).unwrap();
        let mut buf = [0; 65536];
        loop {
            let n = source.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            transfer.append(&buf[..n]).unwrap();
        }
        transfer.finish()
    };
    assert!(install("WEEDOUT_GENERAL").is_err());
    assert_eq!(fs::read(&file).unwrap(), b"damaged");
    install("WEEDOUT_PORTRAIT").unwrap();
    assert_eq!(model.status(&file), Status::Verified);
}
