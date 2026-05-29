import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import FileUpload from './FileUpload.svelte';

function fakeFile(name: string, size: number, type = 'text/plain'): File {
  return new File([new Uint8Array(size)], name, { type });
}

function setFiles(input: HTMLInputElement, files: File[]) {
  // `configurable: true` so we can repeat in the same test.
  Object.defineProperty(input, 'files', { value: files, configurable: true });
}

describe('<FileUpload>', () => {
  it('renders the dropzone with a guidance message', () => {
    const { getByText } = render(FileUpload, {});
    expect(getByText(/Drop files here/i)).toBeInTheDocument();
  });

  it('accepts files via the hidden input change event', async () => {
    const onchange = vi.fn();
    const { container } = render(FileUpload, { props: { onchange } });
    const input = container.querySelector('input[type=file]') as HTMLInputElement;
    const f = fakeFile('script.sh', 100);
    setFiles(input, [f]);
    await fireEvent.change(input);
    expect(onchange).toHaveBeenCalledOnce();
    expect(onchange).toHaveBeenCalledWith([f]);
  });

  it('rejects oversized files with an inline error', async () => {
    const { container, findByRole } = render(FileUpload, {
      props: { maxSizeBytes: 50 },
    });
    const input = container.querySelector('input[type=file]') as HTMLInputElement;
    setFiles(input, [fakeFile('big.bin', 100)]);
    await fireEvent.change(input);
    const err = await findByRole('alert');
    expect(err.textContent).toMatch(/too large/i);
  });

  it('keeps only the latest file when multiple=false (default)', async () => {
    const { container, findByText } = render(FileUpload, {});
    const input = container.querySelector('input[type=file]') as HTMLInputElement;

    setFiles(input, [fakeFile('a.sh', 10)]);
    await fireEvent.change(input);

    setFiles(input, [fakeFile('b.sh', 10)]);
    await fireEvent.change(input);

    await findByText('b.sh');
    expect(container.querySelectorAll('.files li')).toHaveLength(1);
  });

  it('appends when multiple=true', async () => {
    const { container } = render(FileUpload, { props: { multiple: true } });
    const input = container.querySelector('input[type=file]') as HTMLInputElement;

    setFiles(input, [fakeFile('a.sh', 10)]);
    await fireEvent.change(input);
    setFiles(input, [fakeFile('b.sh', 10)]);
    await fireEvent.change(input);

    expect(container.querySelectorAll('.files li')).toHaveLength(2);
  });

  it('remove button removes the file from the list', async () => {
    const { container, getByLabelText } = render(FileUpload, {});
    const input = container.querySelector('input[type=file]') as HTMLInputElement;
    setFiles(input, [fakeFile('toremove.sh', 10)]);
    await fireEvent.change(input);

    await fireEvent.click(getByLabelText('Remove toremove.sh'));
    expect(container.querySelectorAll('.files li')).toHaveLength(0);
  });
});
