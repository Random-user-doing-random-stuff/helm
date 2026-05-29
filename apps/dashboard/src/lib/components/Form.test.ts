import { describe, expect, it, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import Form from './Form.svelte';
import FormField from './FormField.svelte';

describe('<Form>', () => {
  it('renders the body snippet', () => {
    const body = createRawSnippet(() => ({
      render: () => '<button type="submit">Save</button>',
    }));
    const { getByText } = render(Form, {
      props: { values: { x: 1 }, onsubmit: vi.fn(), body },
    });
    expect(getByText('Save')).toBeInTheDocument();
  });

  it('calls onsubmit when validation passes', async () => {
    const onsubmit = vi.fn();
    const body = createRawSnippet(() => ({
      render: () => '<button type="submit">Go</button>',
    }));
    const { container } = render(Form, {
      props: {
        values: { x: 1 },
        validate: () => ({}),
        onsubmit,
        body,
      },
    });
    await fireEvent.submit(container.querySelector('form')!);
    expect(onsubmit).toHaveBeenCalledOnce();
  });

  it('blocks submit when validator returns errors', async () => {
    const onsubmit = vi.fn();
    const body = createRawSnippet(() => ({
      render: () => '<button type="submit">Go</button>',
    }));
    const { container } = render(Form, {
      props: {
        values: { x: 1 },
        validate: () => ({ x: 'bad' }),
        onsubmit,
        body,
      },
    });
    await fireEvent.submit(container.querySelector('form')!);
    expect(onsubmit).not.toHaveBeenCalled();
  });

  it('prevents default browser submit', async () => {
    const body = createRawSnippet(() => ({
      render: () => '<button type="submit">Go</button>',
    }));
    const { container } = render(Form, {
      props: { values: {}, onsubmit: vi.fn(), body },
    });
    const form = container.querySelector('form')!;
    const evt = new SubmitEvent('submit', { cancelable: true, bubbles: true });
    form.dispatchEvent(evt);
    expect(evt.defaultPrevented).toBe(true);
  });
});

describe('<FormField>', () => {
  const child = createRawSnippet(() => ({
    render: () => '<input value="x" />',
  }));

  it('renders label text', () => {
    const { getByText } = render(FormField, {
      props: { label: 'Email', children: child },
    });
    expect(getByText('Email')).toBeInTheDocument();
  });

  it('adds an asterisk when required', () => {
    const { container } = render(FormField, {
      props: { label: 'Name', required: true, children: child },
    });
    expect(container.querySelector('.req')).toBeInTheDocument();
  });

  it('shows the error in role=alert', () => {
    const { getByRole } = render(FormField, {
      props: { label: 'Email', error: 'Required', children: child },
    });
    expect(getByRole('alert')).toHaveTextContent('Required');
  });

  it('shows hint when no error', () => {
    const { getByText, queryByRole } = render(FormField, {
      props: { label: 'Email', hint: 'we never share', children: child },
    });
    expect(getByText('we never share')).toBeInTheDocument();
    expect(queryByRole('alert')).toBeNull();
  });

  it('error takes precedence over hint', () => {
    const { queryByText } = render(FormField, {
      props: { label: 'X', hint: 'tip', error: 'bad', children: child },
    });
    expect(queryByText('tip')).toBeNull();
    expect(queryByText('bad')).toBeInTheDocument();
  });
});
