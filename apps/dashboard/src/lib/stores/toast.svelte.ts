// Toast queue. Globally accessible; rendered by <ToastContainer />.

export type Toast = {
  id: string;
  kind: 'info' | 'success' | 'warn' | 'error' | 'critical';
  title: string;
  description?: string;
  /** Auto-dismiss in ms. Errors/critical default to 0 (require click). */
  duration?: number;
};

class ToastStore {
  items = $state<Toast[]>([]);

  push(t: Omit<Toast, 'id'>) {
    const id = crypto.randomUUID();
    const dur = t.duration ?? (t.kind === 'error' || t.kind === 'critical' ? 0 : 5000);
    this.items = [...this.items, { ...t, id }];
    if (dur > 0) {
      setTimeout(() => this.dismiss(id), dur);
    }
    return id;
  }

  info(title: string, description?: string) {
    return this.push({ kind: 'info', title, description });
  }
  success(title: string, description?: string) {
    return this.push({ kind: 'success', title, description });
  }
  warn(title: string, description?: string) {
    return this.push({ kind: 'warn', title, description });
  }
  error(title: string, description?: string) {
    return this.push({ kind: 'error', title, description });
  }
  critical(title: string, description?: string) {
    return this.push({ kind: 'critical', title, description });
  }

  dismiss(id: string) {
    this.items = this.items.filter((t) => t.id !== id);
  }
}

export const toast = new ToastStore();
