import type { CartLine } from '@pasar-desa/api-client';
import { track } from './browser';

const key = 'pasar.cart.v1';
export const cartEvent = 'pasar:cart';

export function readCart(): CartLine[] {
  try {
    const value: unknown = JSON.parse(localStorage.getItem(key) ?? '[]');
    return Array.isArray(value) ? value.filter((row): row is CartLine =>
      typeof row?.variant_id === 'string' && /^[a-z0-9_-]{1,80}$/i.test(row.variant_id)
      && Number.isInteger(row.quantity) && row.quantity > 0 && row.quantity <= 99).slice(0,100) : [];
  } catch { return []; }
}

export function writeCart(items: CartLine[]) {
  localStorage.setItem(key,JSON.stringify(items));
  window.dispatchEvent(new Event(cartEvent));
}

export function addCart(variant_id: string, quantity: number, stock: number) {
  const items = readCart();
  const current = items.find((line) => line.variant_id === variant_id);
  if ((!current && items.length >= 100) || (current?.quantity ?? 0) + quantity > Math.min(stock,99)) return false;
  if (current) current.quantity += quantity;
  else items.push({variant_id,quantity});
  writeCart(items);
  track('cart_add');
  return true;
}
