import { Injectable, NotFoundException } from '@nestjs/common';
import { OrderRepository } from './order.repository';
import type { Order, LineItem } from './order.types';

@Injectable()
export class OrderService {
  constructor(private readonly repo: OrderRepository) {}

  async getOrder(id: string): Promise<Order> {
    const order = await this.repo.findById(id);
    if (!order) {
      throw new NotFoundException(`Order ${id} not found`);
    }
    return order;
  }

  subtotal(items: LineItem[]): number {
    // Prices are stored in cents to avoid float rounding on totals.
    return items.reduce((sum, item) => sum + item.priceCents * item.qty, 0);
  }

  async cancel(id: string): Promise<void> {
    const order = await this.getOrder(id);
    if (order.status === 'shipped') {
      throw new Error(`Order ${id} already shipped; use the returns flow`);
    }
    await this.repo.updateStatus(id, 'cancelled');
  }
}
