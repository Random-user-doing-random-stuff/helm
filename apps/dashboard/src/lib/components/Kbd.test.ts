import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import Kbd from './Kbd.svelte';

describe('<Kbd>', () => {
  it('renders one <kbd> per key', () => {
    const { container } = render(Kbd, { props: { keys: ['Cmd', 'K'] } });
    const kbds = container.querySelectorAll('kbd');
    expect(kbds).toHaveLength(2);
    expect(kbds[0]).toHaveTextContent('Cmd');
    expect(kbds[1]).toHaveTextContent('K');
  });

  it('inserts a + separator between keys', () => {
    const { container } = render(Kbd, {
      props: { keys: ['Ctrl', 'Shift', 'P'] },
    });
    expect(container.querySelectorAll('.plus')).toHaveLength(2);
  });

  it('omits the separator for a single key', () => {
    const { container } = render(Kbd, { props: { keys: ['Esc'] } });
    expect(container.querySelectorAll('.plus')).toHaveLength(0);
  });
});
