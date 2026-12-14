use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::gateway::domain::{Customer, CustomersPage, Order, OrderItem, OrdersPage};

/// Item de pedido exposto pelo Gateway.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct OrderItemOutDTO {
    pub product_code: String,
    pub description: String,
    pub quantity: u32,
    pub unit_price: f64,
}

impl OrderItemOutDTO {
    pub fn from_domain(item: OrderItem) -> Self {
        Self {
            product_code: item.product_code,
            description: item.description,
            quantity: item.quantity,
            unit_price: item.unit_price,
        }
    }
}

/// Pedido exposto pelo Gateway (contrato interno traduzido pela ACL).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct OrderOutDTO {
    pub number: String,
    pub branch: String,
    pub customer_code: String,
    pub store: String,
    pub issue_date: String,
    pub total_value: f64,
    pub status: String,
    pub items: Vec<OrderItemOutDTO>,
}

impl OrderOutDTO {
    pub fn from_domain(order: Order) -> Self {
        Self {
            number: order.number,
            branch: order.branch,
            customer_code: order.customer_code,
            store: order.store,
            issue_date: order.issue_date,
            total_value: order.total_value,
            status: order.status,
            items: order
                .items
                .into_iter()
                .map(OrderItemOutDTO::from_domain)
                .collect(),
        }
    }
}

/// Página de pedidos exposta pelo Gateway.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct OrdersPageOutDTO {
    pub page: u32,
    pub total_pages: u32,
    pub orders: Vec<OrderOutDTO>,
}

impl OrdersPageOutDTO {
    pub fn from_domain(page: OrdersPage) -> Self {
        Self {
            page: page.page,
            total_pages: page.total_pages,
            orders: page
                .orders
                .into_iter()
                .map(OrderOutDTO::from_domain)
                .collect(),
        }
    }
}

/// Cliente exposto pelo Gateway (contrato interno traduzido pela ACL).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct CustomerOutDTO {
    pub code: String,
    pub store: String,
    pub name: String,
    pub tax_id: String,
    pub city: String,
    pub state: String,
    pub status: String,
}

impl CustomerOutDTO {
    pub fn from_domain(customer: Customer) -> Self {
        Self {
            code: customer.code,
            store: customer.store,
            name: customer.name,
            tax_id: customer.tax_id,
            city: customer.city,
            state: customer.state,
            status: customer.status,
        }
    }
}

/// Página de clientes exposta pelo Gateway.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct CustomersPageOutDTO {
    pub page: u32,
    pub total_pages: u32,
    pub customers: Vec<CustomerOutDTO>,
}

impl CustomersPageOutDTO {
    pub fn from_domain(page: CustomersPage) -> Self {
        Self {
            page: page.page,
            total_pages: page.total_pages,
            customers: page
                .customers
                .into_iter()
                .map(CustomerOutDTO::from_domain)
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order_item() -> OrderItem {
        OrderItem {
            product_code: "PA1001".into(),
            description: "Plano".into(),
            quantity: 2,
            unit_price: 10.5,
        }
    }

    fn order() -> Order {
        Order {
            number: "C000001".into(),
            branch: "01".into(),
            customer_code: "000001".into(),
            store: "01".into(),
            issue_date: "2026-12-01".into(),
            total_value: 21.0,
            status: "Aprovado".into(),
            items: vec![order_item()],
        }
    }

    #[test]
    fn maps_orders_page_from_domain() {
        let dto = OrdersPageOutDTO::from_domain(OrdersPage {
            page: 1,
            total_pages: 1,
            orders: vec![order()],
        });
        assert_eq!(dto.page, 1);
        assert_eq!(dto.orders.len(), 1);
        assert_eq!(dto.orders[0].number, "C000001");
        assert_eq!(dto.orders[0].items[0].product_code, "PA1001");
        assert_eq!(dto.orders[0].items[0].unit_price, 10.5);

        let item = OrderItemOutDTO::from_domain(order_item());
        assert_eq!(item.description, "Plano");
        let single = OrderOutDTO::from_domain(order());
        assert_eq!(single.customer_code, "000001");
    }

    #[test]
    fn maps_customers_page_from_domain() {
        let customer = Customer {
            code: "000001".into(),
            store: "01".into(),
            name: "ACME".into(),
            tax_id: "12.345.678/0001-90".into(),
            city: "Sao Paulo".into(),
            state: "SP".into(),
            status: "Ativo".into(),
        };
        let single = CustomerOutDTO::from_domain(customer.clone());
        assert_eq!(single.name, "ACME");

        let dto = CustomersPageOutDTO::from_domain(CustomersPage {
            page: 1,
            total_pages: 1,
            customers: vec![customer],
        });
        assert_eq!(dto.customers.len(), 1);
        assert_eq!(dto.customers[0].tax_id, "12.345.678/0001-90");
    }
}
