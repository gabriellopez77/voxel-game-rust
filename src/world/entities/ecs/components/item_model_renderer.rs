use std::{cell::RefCell, rc::Rc};

use crate::{math::InterporlatedTransform, render::Mesh};


pub struct ItemModelRender {
    pub mesh: Rc<RefCell<Mesh>>,
    pub transform: InterporlatedTransform,

    pub count: i32,
}

unsafe impl Send for ItemModelRender {}
unsafe impl Sync for ItemModelRender {}

impl ItemModelRender {
    pub fn new(mesh: Rc<RefCell<Mesh>>) -> Self {
        Self {
            mesh,

            transform: InterporlatedTransform::new(),

            count: 0,
        }
    }
}
