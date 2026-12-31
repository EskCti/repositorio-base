#[derive(Clone)]
pub struct NavItem {
    pub label: &'static str,
    pub href: &'static str,
}

pub fn main_nav_items() -> Vec<NavItem> {
    vec![
        NavItem {
            label: "Dashboard",
            href: "/",
        },
        NavItem {
            label: "Projetos",
            href: "/projects",
        },
        NavItem {
            label: "Equipes",
            href: "/teams",
        },
        NavItem {
            label: "Tecnologias",
            href: "/technologies",
        },
        NavItem {
            label: "Showcase",
            href: "/showcase",
        },
        NavItem {
            label: "Trilha Protheus",
            href: "/protheus",
        },
        NavItem {
            label: "Processamento em Lote",
            href: "/bulk",
        },
        NavItem {
            label: "Feature Flags",
            href: "/flags",
        },
        NavItem {
            label: "PDF",
            href: "/pdf",
        },
        NavItem {
            label: "Precificador",
            href: "/pricing",
        },
        NavItem {
            label: "Observabilidade",
            href: "/observability",
        },
    ]
}
