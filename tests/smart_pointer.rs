#![cfg(feature = "std")]

use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Arc, Mutex, RwLock},
};

use sorted_insert::*;

#[test]
fn rc() {
    let mut v: Vec<Rc<isize>> = Vec::new();

    assert_eq!(0, v.sorted_insert_asc(Rc::new(1)));
    assert_eq!([Rc::new(1)], v.as_slice());

    let mut v: Vec<Rc<isize>> = Vec::new();

    assert_eq!(0, v.sorted_insert_asc_binary(Rc::new(1)));
    assert_eq!([Rc::new(1)], v.as_slice());

    let mut v: Vec<Rc<isize>> = Vec::new();

    assert_eq!(0, v.sorted_insert_desc(Rc::new(1)));
    assert_eq!([Rc::new(1)], v.as_slice());

    let mut v: Vec<Rc<isize>> = Vec::new();

    assert_eq!(0, v.sorted_insert_desc_binary(Rc::new(1)));
    assert_eq!([Rc::new(1)], v.as_slice());
}

#[test]
fn rc_refcell() {
    let mut v: Vec<Rc<RefCell<isize>>> = Vec::new();

    assert_eq!(0, v.sorted_insert_asc(Rc::new(RefCell::new(1))));
    assert_eq!([Rc::new(RefCell::new(1))], v.as_slice());

    let mut v: Vec<Rc<RefCell<isize>>> = Vec::new();

    assert_eq!(0, v.sorted_insert_asc_binary(Rc::new(RefCell::new(1))));
    assert_eq!([Rc::new(RefCell::new(1))], v.as_slice());

    let mut v: Vec<Rc<RefCell<isize>>> = Vec::new();

    assert_eq!(0, v.sorted_insert_desc(Rc::new(RefCell::new(1))));
    assert_eq!([Rc::new(RefCell::new(1))], v.as_slice());

    let mut v: Vec<Rc<RefCell<isize>>> = Vec::new();

    assert_eq!(0, v.sorted_insert_desc_binary(Rc::new(RefCell::new(1))));
    assert_eq!([Rc::new(RefCell::new(1))], v.as_slice());
}

#[test]
fn arc() {
    let mut v: Vec<Arc<isize>> = Vec::new();

    assert_eq!(0, v.sorted_insert_asc(Arc::new(1)));
    assert_eq!([Arc::new(1)], v.as_slice());

    let mut v: Vec<Arc<isize>> = Vec::new();

    assert_eq!(0, v.sorted_insert_asc_binary(Arc::new(1)));
    assert_eq!([Arc::new(1)], v.as_slice());

    let mut v: Vec<Arc<isize>> = Vec::new();

    assert_eq!(0, v.sorted_insert_desc(Arc::new(1)));
    assert_eq!([Arc::new(1)], v.as_slice());

    let mut v: Vec<Arc<isize>> = Vec::new();

    assert_eq!(0, v.sorted_insert_desc_binary(Arc::new(1)));
    assert_eq!([Arc::new(1)], v.as_slice());
}

#[test]
fn arc_mutex() {
    let mut v: Vec<Arc<Mutex<isize>>> = Vec::new();

    assert_eq!(0, v.sorted_insert_asc(Arc::new(Mutex::new(1))));
    assert_eq!(vec![1], v.as_slice().iter().map(|e| *e.lock().unwrap()).collect::<Vec<isize>>());

    let mut v: Vec<Arc<Mutex<isize>>> = Vec::new();

    assert_eq!(0, v.sorted_insert_asc_binary(Arc::new(Mutex::new(1))));
    assert_eq!(vec![1], v.as_slice().iter().map(|e| *e.lock().unwrap()).collect::<Vec<isize>>());

    let mut v: Vec<Arc<Mutex<isize>>> = Vec::new();

    assert_eq!(0, v.sorted_insert_desc(Arc::new(Mutex::new(1))));
    assert_eq!(vec![1], v.as_slice().iter().map(|e| *e.lock().unwrap()).collect::<Vec<isize>>());

    let mut v: Vec<Arc<Mutex<isize>>> = Vec::new();

    assert_eq!(0, v.sorted_insert_desc_binary(Arc::new(Mutex::new(1))));
    assert_eq!(vec![1], v.as_slice().iter().map(|e| *e.lock().unwrap()).collect::<Vec<isize>>());
}

#[test]
fn arc_rw_lock() {
    let mut v: Vec<Arc<RwLock<isize>>> = Vec::new();

    assert_eq!(0, v.sorted_insert_asc(Arc::new(RwLock::new(1))));
    assert_eq!(vec![1], v.as_slice().iter().map(|e| *e.read().unwrap()).collect::<Vec<isize>>());

    let mut v: Vec<Arc<RwLock<isize>>> = Vec::new();

    assert_eq!(0, v.sorted_insert_asc_binary(Arc::new(RwLock::new(1))));
    assert_eq!(vec![1], v.as_slice().iter().map(|e| *e.read().unwrap()).collect::<Vec<isize>>());

    let mut v: Vec<Arc<RwLock<isize>>> = Vec::new();

    assert_eq!(0, v.sorted_insert_desc(Arc::new(RwLock::new(1))));
    assert_eq!(vec![1], v.as_slice().iter().map(|e| *e.read().unwrap()).collect::<Vec<isize>>());

    let mut v: Vec<Arc<RwLock<isize>>> = Vec::new();

    assert_eq!(0, v.sorted_insert_desc_binary(Arc::new(RwLock::new(1))));
    assert_eq!(vec![1], v.as_slice().iter().map(|e| *e.read().unwrap()).collect::<Vec<isize>>());
}

#[test]
fn arc_mutex_multiple() {
    let mut v: Vec<Arc<Mutex<isize>>> = Vec::new();

    v.sorted_insert_asc(Arc::new(Mutex::new(3)));
    v.sorted_insert_asc(Arc::new(Mutex::new(1)));
    v.sorted_insert_asc(Arc::new(Mutex::new(2)));

    assert_eq!(
        vec![1, 2, 3],
        v.as_slice().iter().map(|e| *e.lock().unwrap()).collect::<Vec<isize>>()
    );

    let mut v: Vec<Arc<Mutex<isize>>> = Vec::new();

    v.sorted_insert_asc_binary(Arc::new(Mutex::new(3)));
    v.sorted_insert_asc_binary(Arc::new(Mutex::new(1)));
    v.sorted_insert_asc_binary(Arc::new(Mutex::new(2)));

    assert_eq!(
        vec![1, 2, 3],
        v.as_slice().iter().map(|e| *e.lock().unwrap()).collect::<Vec<isize>>()
    );

    let mut v: Vec<Arc<Mutex<isize>>> = Vec::new();

    v.sorted_insert_desc(Arc::new(Mutex::new(3)));
    v.sorted_insert_desc(Arc::new(Mutex::new(1)));
    v.sorted_insert_desc(Arc::new(Mutex::new(2)));

    assert_eq!(
        vec![3, 2, 1],
        v.as_slice().iter().map(|e| *e.lock().unwrap()).collect::<Vec<isize>>()
    );
}

#[test]
fn arc_rw_lock_multiple() {
    let mut v: Vec<Arc<RwLock<isize>>> = Vec::new();

    v.sorted_insert_asc(Arc::new(RwLock::new(3)));
    v.sorted_insert_asc(Arc::new(RwLock::new(1)));
    v.sorted_insert_asc(Arc::new(RwLock::new(2)));

    assert_eq!(
        vec![1, 2, 3],
        v.as_slice().iter().map(|e| *e.read().unwrap()).collect::<Vec<isize>>()
    );

    let mut v: Vec<Arc<RwLock<isize>>> = Vec::new();

    v.sorted_insert_asc_binary(Arc::new(RwLock::new(3)));
    v.sorted_insert_asc_binary(Arc::new(RwLock::new(1)));
    v.sorted_insert_asc_binary(Arc::new(RwLock::new(2)));

    assert_eq!(
        vec![1, 2, 3],
        v.as_slice().iter().map(|e| *e.read().unwrap()).collect::<Vec<isize>>()
    );

    let mut v: Vec<Arc<RwLock<isize>>> = Vec::new();

    v.sorted_insert_desc(Arc::new(RwLock::new(3)));
    v.sorted_insert_desc(Arc::new(RwLock::new(1)));
    v.sorted_insert_desc(Arc::new(RwLock::new(2)));

    assert_eq!(
        vec![3, 2, 1],
        v.as_slice().iter().map(|e| *e.read().unwrap()).collect::<Vec<isize>>()
    );
}

#[test]
fn arc_mutex_reinsert_same_arc() {
    // re-inserting an Arc already present must not deadlock; the ptr_eq guard skips locking it twice
    let shared = Arc::new(Mutex::new(2));

    let mut v: Vec<Arc<Mutex<isize>>> =
        vec![Arc::new(Mutex::new(1)), shared.clone(), Arc::new(Mutex::new(3))];

    assert_eq!(2, v.sorted_insert_asc(shared.clone()));
    assert_eq!(
        vec![1, 2, 2, 3],
        v.as_slice().iter().map(|e| *e.lock().unwrap()).collect::<Vec<isize>>()
    );

    let shared = Arc::new(Mutex::new(2));

    let mut v: Vec<Arc<Mutex<isize>>> =
        vec![Arc::new(Mutex::new(1)), shared.clone(), Arc::new(Mutex::new(3))];

    assert_eq!(2, v.sorted_insert_asc_binary(shared.clone()));
    assert_eq!(
        vec![1, 2, 2, 3],
        v.as_slice().iter().map(|e| *e.lock().unwrap()).collect::<Vec<isize>>()
    );
}

#[test]
fn arc_rw_lock_reinsert_same_arc() {
    // re-inserting an Arc already present must not lock the same RwLock twice; the ptr_eq guard skips it
    let shared = Arc::new(RwLock::new(2));

    let mut v: Vec<Arc<RwLock<isize>>> =
        vec![Arc::new(RwLock::new(1)), shared.clone(), Arc::new(RwLock::new(3))];

    assert_eq!(2, v.sorted_insert_asc(shared.clone()));
    assert_eq!(
        vec![1, 2, 2, 3],
        v.as_slice().iter().map(|e| *e.read().unwrap()).collect::<Vec<isize>>()
    );

    let shared = Arc::new(RwLock::new(2));

    let mut v: Vec<Arc<RwLock<isize>>> =
        vec![Arc::new(RwLock::new(1)), shared.clone(), Arc::new(RwLock::new(3))];

    assert_eq!(2, v.sorted_insert_asc_binary(shared.clone()));
    assert_eq!(
        vec![1, 2, 2, 3],
        v.as_slice().iter().map(|e| *e.read().unwrap()).collect::<Vec<isize>>()
    );
}
