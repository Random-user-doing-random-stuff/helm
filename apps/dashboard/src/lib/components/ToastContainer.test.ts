import { beforeEach, describe, expect, it } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import ToastContainer from './ToastContainer.svelte';
import { toast } from '$lib/stores/toast.svelte';

describe('<ToastContainer>', () => {
  beforeEach(() => {
    for (const t of [...toast.items]) toast.dismiss(t.id);
  });

  it('renders nothing when the queue is empty', () => {
    const { container } = render(ToastContainer);
    expect(container.querySelectorAll('.toast')).toHaveLength(0);
  });

  it('renders a toast when pushed to the store', async () => {
    const { container, findByText } = render(ToastContainer);
    toast.success('Saved', 'all good');
    expect(await findByText('Saved')).toBeInTheDocument();
    expect(container.querySelector('.toast')).toHaveAttribute('data-kind', 'success');
  });

  it('error toasts use role=alert; non-error use role=status', async () => {
    const { findByText } = render(ToastContainer);
    toast.error('Boom');
    const err = (await findByText('Boom')).closest('.toast')!;
    expect(err.getAttribute('role')).toBe('alert');

    toast.info('Heads up');
    const info = (await findByText('Heads up')).closest('.toast')!;
    expect(info.getAttribute('role')).toBe('status');
  });

  it('clicking the close button removes the toast', async () => {
    const { container, findByText, findByLabelText } = render(ToastContainer);
    toast.info('Hi');
    await findByText('Hi');
    await fireEvent.click(await findByLabelText('Dismiss'));
    expect(container.querySelectorAll('.toast')).toHaveLength(0);
  });
});
