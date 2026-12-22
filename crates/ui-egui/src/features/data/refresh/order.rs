        match self {
            Order::Tabs => Order::Name,
            Order::Name => Order::NameBackwards,
            Order::NameBackwards => Order::Tabs,
        }
    }

        match self {
            Order::Tabs => "tabs",
            Order::Name => "name",
            Order::NameBackwards => "name_backwards",
        }
    }
}

