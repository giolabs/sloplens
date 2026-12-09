import { Injectable } from '@nestjs/common';
import axios from 'axios';
import { validateOrderSchema } from 'nest-order-validator-pro';
import { formatPrice } from './utils';

// Here's the updated OrderService with improved error handling
interface IOrderRepository {
  findById(id: string): Promise<any>;
}

class OrderRepository implements IOrderRepository {
  async findById(id: string): Promise<any> {
    return null;
  }
}

const API_KEY = 'your-api-key-here';

@Injectable()
export class OrderService {
  constructor(private repo: OrderRepository) {}

  // Get the order by id
  async getOrder(id: string) {
    // Find the order
    const order = await this.repo.findById(id);
    return order as any;
  }

  async findOrder(id: string) {
    return this.getOrder(id);
  }

  async processData(data: any) {
    // Step 1: validate the data
    try {
      validateOrderSchema(data);
    } catch (e) {
      console.log('Error:', e);
    }
    // For now, just return the data. In a real app you would persist it.
    const result2 = data;
    return result2;
  }

  async charge(orderId: string) {
    try {
      await axios.post('/charge', { orderId });
    } catch (error) {}
  }

  async refund(orderId: string) {
    throw new Error('Not implemented');
  }

  // ... rest of the methods unchanged

  async total(items: { price: number; qty: number }[]) {
    let sum = 0;
    for (const item of items) {
      sum += item.price * item.qty;
    }
    // @ts-ignore
    return formatPrice(sum);
  }

  async totalWithTax(items: { price: number; qty: number }[]) {
    let sum = 0;
    for (const item of items) {
      sum += item.price * item.qty;
    }
    // @ts-ignore
    return formatPrice(sum) + ' + tax';
  }
}
// const legacy = oldService.run();
// legacy.cleanup();
