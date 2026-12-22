export interface Envelope<T> {
  data: T;
  page?: { next_cursor: string | null };
}
export interface ApiProblem {
  code: string;
  message: string;
  fields: Record<string, unknown>;
  request_id: string;
}
export interface Category { id: string; slug: string; name: string }
export interface DirectRoute {
  destination_id: string;
  road_m: number;
  travel_min: number;
  revision: string;
  updated_at: number;
}
export interface Area { direct_routes?: DirectRoute[]; id: string; name: string; fee_idr?: number; latitude?: number | null; longitude?: number | null; bps_code?: string | null; kemendagri_code?: string | null; parent_name?: string | null; parent_bps_code?: string | null; via_center?: number; reference_road_m?: number | null; reference_travel_min?: number | null; road_m?: number | null; travel_min?: number | null }
export interface Variant { id: string; label: string; price_idr: number; stock: number; active?: number; version?: number }
export interface Store {
  id: string;
  slug: string;
  name: string;
  description: string;
  public_location: string;
  public_contact: string | null;
  pickup: number;
  pickup_instructions: string | null;
  delivery: number;
}
export interface Product {
  id: string;
  slug: string;
  name: string;
  description: string;
  category_name: string;
  category_slug: string;
  store_id: string;
  store_slug: string;
  store_name: string;
  price_idr: number;
  max_price_idr: number;
  stock: number;
  variant_count: number;
  image: string | null;
  image_alt: string | null;
}
export interface ProductDetail extends Product {
  variants: Variant[];
  images: { url: string; alt: string }[];
  store: Store;
}
export interface User { id: string; display_name: string; phone: string | null; admin: boolean }
export interface PublicConfig {
  identity: { apiKey: string; authDomain: string; projectId: string } | null;
  sid_url: string | null;
  support_url: string | null;
}
export interface CartLine { variant_id: string; quantity: number }
export interface CartVariant extends Variant { slug: string; name: string; store_id: string; store_name: string; image: string | null }
export interface QuoteRequest {
  store_id: string; items: CartLine[]; fulfillment: 'pickup' | 'delivery'; area_id: string | null;
}
export interface QuoteItem extends CartLine {
  product_name: string; variant_label: string; unit_price_idr: number; line_total_idr: number;
}
export interface Quote extends Omit<QuoteRequest, 'items'> {
  store_name: string; items: QuoteItem[]; subtotal_idr: number; delivery_fee_idr: number; total_idr: number;
  pickup_instructions: string | null; area_name: string | null; quote_fingerprint: string; expires_at: string;
}
export interface OrderSummary {
  image?: string | null; product_name?: string | null;
  id: string; order_number: string; status: string; fulfillment: string; store_name_snapshot: string; total_idr: number;
  created_at: string; confirm_by: string; item_count: number; payment_status: string;
}
export interface Order extends OrderSummary {
  version: number; subtotal_idr: number; delivery_fee_idr: number; recipient_name: string; recipient_phone: string;
  delivery_latitude?: number | null; delivery_longitude?: number | null;
  address_snapshot: string | null; pickup_instructions_snapshot: string | null; area_name_snapshot: string | null;
  store_status: string; transition_reason: string | null;
  items: (CartLine & { product_name_snapshot: string; variant_label_snapshot: string; line_total_idr: number })[];
  events: { to_status: string; reason: string | null; created_at: string }[];
}
export interface SellerStore extends Omit<Store, 'delivery'> {
  origin_area_id?: string | null;
  version: number; status: string; reason: string | null; areas: { via_center?: number; area_id: string; name: string; fee_idr: number; road_m?: number | null; travel_min?: number | null; per_km_idr?: number; per_min_idr?: number }[];
}
export interface SellerProduct {
  id: string; slug: string; name: string; description: string; status: string; reason: string | null; version: number;
  category_id: string; price_idr: number | null; stock: number; variants: Variant[];
  images: { media_id: string; alt_text: string }[];
  movements: { kind: string; delta: number; reason: string | null; created_at: string; label: string }[];
}
