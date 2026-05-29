<script lang="ts" generics="T extends Record<string, unknown>">
  // Minimal form scaffold. The parent owns the values via $state; Form
  // wraps submit, runs a validator, and exposes per-field errors via the
  // `body` snippet.
  //
  // Usage:
  //   let values = $state({ email: '', password: '' });
  //   const validate = (v) => {
  //     const errs = {};
  //     if (!v.email) errs.email = 'Required';
  //     return errs;
  //   };
  //   <Form {values} {validate} onsubmit={(v) => api.save(v)}>
  //     {#snippet body({ errors, submitting })}
  //       <FormField label="Email" error={errors.email}>
  //         <Input bind:value={values.email} invalid={!!errors.email} />
  //       </FormField>
  //       <Button type="submit" loading={submitting}>Save</Button>
  //     {/snippet}
  //   </Form>

  import type { Snippet } from 'svelte';

  type Errors<V> = Partial<Record<keyof V, string>>;
  type Ctx<V> = { errors: Errors<V>; submitting: boolean };

  let {
    values,
    validate,
    onsubmit,
    body,
  }: {
    /** The reactive values object (parent's $state). Read-only here. */
    values: T;
    /** Synchronous validator. Return an object with one error per invalid field. */
    validate?: (values: T) => Errors<T>;
    onsubmit: (values: T) => void | Promise<void>;
    body: Snippet<[Ctx<T>]>;
  } = $props();

  let errors = $state<Errors<T>>({});
  let submitting = $state(false);

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (validate) {
      errors = validate(values);
      if (Object.keys(errors).length > 0) return;
    } else {
      errors = {};
    }
    submitting = true;
    try {
      await onsubmit(values);
    } finally {
      submitting = false;
    }
  }
</script>

<form onsubmit={submit} novalidate>
  {@render body({
    get errors() {
      return errors;
    },
    get submitting() {
      return submitting;
    },
  } as Ctx<T>)}
</form>
