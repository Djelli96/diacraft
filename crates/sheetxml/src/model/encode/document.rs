            let ColorEntry { ix, rgb } = c;
            let mut e = self.elem(el::COLOR);
            Self::put_u32(&mut e, at::IX, *ix, 0);
            self.put_req(&mut e, at::RGB, rgb)?;
            let mut e = self.elem(el::SOLUTION);
            let inner = self.raw_element_el(solution)?;
            self.add(&mut e, inner)?;
        }
        // The shape data sets: the `Custom_Property_Sets` element the model makes of them, kept whole, as the application's own data is.
            let mut e = self.elem(el::PAGE_REF);
            Self::put_u32(&mut e, at::ID, page.id, 0);
            self.put_str(&mut e, at::PART, &name)?;
            let mut e = self.elem(el::MASTER_REF);
            Self::put_u32(&mut e, at::ID, master.id, 0);
            self.put_str(&mut e, at::PART, &name)?;
