use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Open,
    Shipped,
    Cancelled,
}

#[derive(Debug)]
pub enum OrderError {
    NotFound(u64),
    AlreadyShipped(u64),
}

impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderError::NotFound(id) => write!(f, "order {id} not found"),
            OrderError::AlreadyShipped(id) => write!(f, "order {id} already shipped; use the returns flow"),
        }
    }
}

#[derive(Default)]
pub struct Orders {
    status: HashMap<u64, Status>,
}

impl Orders {
    pub fn cancel(&mut self, id: u64) -> Result<(), OrderError> {
        let status = self.status.get_mut(&id).ok_or(OrderError::NotFound(id))?;
        if *status == Status::Shipped {
            return Err(OrderError::AlreadyShipped(id));
        }
        *status = Status::Cancelled;
        Ok(())
    }

    /// Prices are stored in cents to avoid float rounding on totals.
    pub fn subtotal(items: &[(u64, u32)]) -> u64 {
        items.iter().map(|(cents, qty)| cents * u64::from(*qty)).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelling_a_missing_order_fails() {
        let mut orders = Orders::default();
        assert!(orders.cancel(7).is_err());
    }
}
