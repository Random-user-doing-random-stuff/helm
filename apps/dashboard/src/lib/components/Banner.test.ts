import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import Banner from './Banner.svelte';

const child = (t: string) => createRawSnippet(() => ({ render: () => t }));

describe('<Banner>', () => {
  it('renders title and children', () => {
    const { getByText } = render(Banner, {
      props: { title: 'Heads up', children: child('Disk above 80%') },
    });
    expect(getByText('Heads up')).toBeInTheDocument();
    expect(getByText('Disk above 80%')).toBeInTheDocument();
  });

  it('passes kind to data attribute', () => {
    const { container } = render(Banner, {
      props: { kind: 'error', children: child('boom') },
    });
    expect(container.querySelector('.banner')).toHaveAttribute('data-kind', 'error');
  });

  it('uses role=alert for error kind, role=status otherwise', () => {
    const err = render(Banner, {
      props: { kind: 'error', children: child('x') },
    });
    expect(err.container.querySelector('.banner')).toHaveAttribute('role', 'alert');
    const info = render(Banner, {
      props: { kind: 'info', children: child('x') },
    });
    expect(info.container.querySelector('.banner')).toHaveAttribute('role', 'status');
  });

  it('does not render dismiss button by default', () => {
    const { queryByLabelText } = render(Banner, {
      props: { children: child('x') },
    });
    expect(queryByLabelText('Dismiss')).toBeNull();
  });

  it('dismiss button fires ondismiss', async () => {
    const ondismiss = vi.fn();
    const { getByLabelText } = render(Banner, {
      props: { dismissible: true, ondismiss, children: child('x') },
    });
    await fireEvent.click(getByLabelText('Dismiss'));
    expect(ondismiss).toHaveBeenCalledOnce();
  });
});
