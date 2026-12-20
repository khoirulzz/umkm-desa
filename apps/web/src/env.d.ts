/// <reference types="@cloudflare/workers-types" />
declare namespace Cloudflare {
  interface Env {
    FEATURED_STORE_SLUG?: string;
    APP_ORIGIN?: string;
    SID_URL?: string;
    SUPPORT_URL?: string;
    FIREBASE_AUTH_DOMAIN?: string;
  }
}
