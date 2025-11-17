#![feature(rustc_private)]
extern crate rustc_public;

extern crate rustc_driver;
extern crate rustc_interface;
extern crate rustc_middle;

use rustc_public::CrateDef;

fn main() {
    let (tx, rx) = std::sync::mpsc::sync_channel(0);

    let t1 = std::thread::spawn(move || {
        rustc_public::run!(&["rustc".to_owned(), "./demo/foo.rs".to_owned()], || {
            let this_crate = rustc_public::local_crate();
            print_crate_info(&this_crate);

            tx.send(this_crate).unwrap();

            ControlFlow::<()>::Continue(())
        })
        .unwrap();
    });

    let t2 = std::thread::spawn(move || {
        rustc_public::run!(
            &["rustc".to_owned(), "./demo/bar.rs".to_owned()],
            move || {
                let this_crate = rustc_public::local_crate();
                print_crate_info(&this_crate);

                let that_crate = rx.recv().unwrap();
                print_crate_info(&that_crate);

                ControlFlow::<()>::Continue(())
            }
        )
        .unwrap();
    });

    t1.join().unwrap();
    t2.join().unwrap();

    fn print_crate_info(krate: &rustc_public::Crate) {
        let tid = std::thread::current().id();

        for func in krate.fn_defs() {
            println!(
                "{tid:?} -- crate {} has function {}",
                krate.name,
                func.name()
            )
        }
    }
}
