export type ConnState = "connecting" | "ready" | "closed" | "no-host" | "denied";

export interface Summary {
  id: string;
  title: string;
  type: string;
  username?: string | null;
  totp?: boolean;
  sites?: string[];
}

export interface PasskeyInfo {
  item: string;
  title: string;
  credentialId: string;
  userName?: string;
  displayName?: string;
}

export interface Status {
  state: ConnState;
  locked: boolean;
}

export type MenuMode = "login" | "new-password" | "otp" | "card" | "identity" | "passkey-create" | "passkey-get";

export interface PasskeyAsk {
  rpId: string;
  userName?: string;
  allow?: string[];
  hash?: string;
}

export interface MenuData extends Status {
  mode: MenuMode;
  host: string;
  items: Summary[];
  passkeys: PasskeyInfo[];
  rpId?: string;
  userName?: string;
}
