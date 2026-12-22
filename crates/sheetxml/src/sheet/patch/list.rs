        // trailers[k]: the nodes before item k (k = 0), or after item k - 1.
        let mut trailers: Vec<Vec<Node>> = vec![Vec::new()];
        for node in children {
            match node {
                Node::El(child) => {
                        trailers.push(Vec::new());
                    } else if let Some(last) = trailers.last_mut() {
                        last.push(Node::El(child));
                    }
                }
                other => {
                    if let Some(last) = trailers.last_mut() {
                        last.push(other);
                    }
                }
            }
        }
            return Err(PatchError::Mismatch("a part does not hold the items the model was read from").into());
        }
        // The chain of an item: the trailer after it, and the trailers after the items taken out right behind it. The start's chain is the same
        // for the nodes before the first item.
        let take_chain = |start: usize, trailers: &mut Vec<Vec<Node>>| -> Vec<Node> {
            let mut chain = trailers.get_mut(start).map(std::mem::take).unwrap_or_default();
            let mut k = start;
            while k < n && !used.get(k).copied().unwrap_or(true) {
                k += 1;
                if let Some(t) = trailers.get_mut(k) {
                    chain.append(t);
                }
            }
            chain
        };
        let mut started = false;
        let mut pending: Vec<Node> = Vec::new();
        let mut failure: Option<E> = None;
            match matched.get(j).copied().flatten() {
                Some(i) => {
                    if !started {
                        started = true;
                        lead.splice(at..at, std::mem::take(&mut lead_new));
                        out.append(&mut lead);
                    }
                    out.append(&mut pending);
                        failure = Some(PatchError::Mismatch("an item of the model has no element").into());
                        break;
                    };
                        failure = Some(PatchError::Mismatch("an item of the model was matched twice").into());
                        break;
                    };
                    Ok(made) => {
                        let made = Node::El(made);
                        if started { out.push(made) } else { lead_new.push(made) }
                    }
                    Err(error) => {
                        failure = Some(error);
                        break;
                    }
                },
            }
        }
        if let Some(error) = failure {
            // Every child goes back: what was moved to `out`, the start if it was not moved, the chain waiting to follow an item, and then the
            // items and trailers not reached, in the order they were found. The new items made (`lead_new`) were never in the tree.
            if !started {
                out.append(&mut lead);
            }
            lead.splice(at..at, lead_new);
            out.append(&mut lead);
        }
        out.append(&mut pending);
        // Whatever is left belongs to no item that is there: it is kept, last, and not dropped.
