    /// The `ID` the first new member of the instance is given, when its members change. The members are made again from those the instance holds when the change is written, so that what
    /// the update wrote to a member that stays (the glue of a connector that came off, a hold that was released) is kept.
        self.at.page
    }

    /// The places, from the top of the page, of the outermost members the change takes away.
        self.leaving.paths.iter().map(|below| self.at.path.iter().chain(below).copied().collect())
    }

    /// The `ID`s of the members inside the ones the change takes away that stay.
