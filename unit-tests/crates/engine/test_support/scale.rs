    previous: Option<&'static Tables>,
    _thread: std::marker::PhantomData<*const ()>,
}

impl Drop for Installed {
    fn drop(&mut self) {
        INSTALLED.with(|c| c.set(self.previous));
    }
}

    let tables: &'static Tables = Box::leak(Box::new(Tables::new(rows)));
    Installed { previous: INSTALLED.with(|c| c.replace(Some(tables))), _thread: std::marker::PhantomData }
}

