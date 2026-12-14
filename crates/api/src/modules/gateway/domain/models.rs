/// Item de pedido traduzido pela ACL do Protheus.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderItem {
    pub product_code: String,
    pub description: String,
    pub quantity: u32,
    pub unit_price: f64,
}

/// Pedido de venda no contrato interno estável do Gateway.
#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub number: String,
    pub branch: String,
    pub customer_code: String,
    pub store: String,
    pub issue_date: String,
    pub total_value: f64,
    pub status: String,
    pub items: Vec<OrderItem>,
}

/// Página de pedidos retornada pelo Gateway.
#[derive(Debug, Clone, PartialEq)]
pub struct OrdersPage {
    pub page: u32,
    pub total_pages: u32,
    pub orders: Vec<Order>,
}

/// Cliente no contrato interno estável do Gateway.
#[derive(Debug, Clone, PartialEq)]
pub struct Customer {
    pub code: String,
    pub store: String,
    pub name: String,
    pub tax_id: String,
    pub city: String,
    pub state: String,
    pub status: String,
}

/// Página de clientes retornada pelo Gateway.
#[derive(Debug, Clone, PartialEq)]
pub struct CustomersPage {
    pub page: u32,
    pub total_pages: u32,
    pub customers: Vec<Customer>,
}
