import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import EmptyState from './EmptyState.svelte';

describe('<EmptyState>', () => {
  it('renders the title in an h3', () => {
    const { getByRole } = render(EmptyState, {
      props: { title: 'Nothing here' },
    });
    expect(getByRole('heading', { level: 3 })).toHaveTextContent('Nothing here');
  });

  it('renders the optional description', () => {
    const { getByText } = render(EmptyState, {
      props: { title: 'Empty', description: 'Try a filter' },
    });
    expect(getByText('Try a filter')).toBeInTheDocument();
  });

  it('omits the description paragraph when not provided', () => {
    const { container } = render(EmptyState, { props: { title: 'Empty' } });
    expect(container.querySelector('p')).toBeNull();
  });

  it('renders the actions snippet when provided', () => {
    const { getByText } = render(EmptyState, {
      props: {
        title: 'Empty',
        actions: createRawSnippet(() => ({
          render: () => '<button>Add</button>',
        })),
      },
    });
    expect(getByText('Add')).toBeInTheDocument();
  });
});
