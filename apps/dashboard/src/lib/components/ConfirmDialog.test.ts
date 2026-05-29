import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import ConfirmDialog from './ConfirmDialog.svelte';

describe('<ConfirmDialog>', () => {
  it('renders title and body when open', () => {
    const { getByRole, getByText } = render(ConfirmDialog, {
      props: {
        open: true,
        title: 'Reboot?',
        body: 'This will reboot the device.',
      },
    });
    expect(getByRole('dialog')).toBeInTheDocument();
    expect(getByText('Reboot?')).toBeInTheDocument();
    expect(getByText('This will reboot the device.')).toBeInTheDocument();
  });

  it('confirm button is enabled when no typeToConfirm guard', async () => {
    const onconfirm = vi.fn();
    const { getByText } = render(ConfirmDialog, {
      props: { open: true, title: 'OK?', body: 'ok', onconfirm },
    });
    const btn = getByText('Confirm') as HTMLButtonElement;
    expect(btn).not.toBeDisabled();
    await fireEvent.click(btn);
    expect(onconfirm).toHaveBeenCalledOnce();
  });

  it('typeToConfirm disables confirm until the right string is typed', async () => {
    const { container, getByText } = render(ConfirmDialog, {
      props: {
        open: true,
        title: 'Delete?',
        body: 'Type the magic word.',
        typeToConfirm: 'DELETE',
        destructive: true,
      },
    });
    const confirm = getByText('Confirm') as HTMLButtonElement;
    expect(confirm).toBeDisabled();

    const input = container.querySelector('input') as HTMLInputElement;
    await fireEvent.input(input, { target: { value: 'delete' } });
    expect(confirm).toBeDisabled(); // case-sensitive

    await fireEvent.input(input, { target: { value: 'DELETE' } });
    expect(confirm).not.toBeDisabled();
  });

  it('cancel button calls oncancel and does not call onconfirm', async () => {
    const onconfirm = vi.fn();
    const oncancel = vi.fn();
    const { getByText } = render(ConfirmDialog, {
      props: { open: true, title: 'X', body: 'y', onconfirm, oncancel },
    });
    await fireEvent.click(getByText('Cancel'));
    expect(oncancel).toHaveBeenCalledOnce();
    expect(onconfirm).not.toHaveBeenCalled();
  });
});
