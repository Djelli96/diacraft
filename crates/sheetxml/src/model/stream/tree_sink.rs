        self.root.ok_or_else(|| CodecError::malformed("document", "a part with no root"))
    }
}

impl PartSink for TreeSink {
    fn head(&mut self, root: &El) -> Result<(), CodecError> {
        self.root = Some(El { name: root.name.clone(), attrs: root.attrs.clone(), children: Vec::new() });
        Ok(())
    }

    fn child(&mut self, node: Node) -> Result<(), CodecError> {
        match self.root.as_mut() {
            Some(root) => {
                root.children.push(node);
                Ok(())
            }
            None => Err(CodecError::malformed("document", "a child of a part before its root")),
        }
    }
}
