import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/svelte';
import MetricGauge from './MetricGauge.svelte';

describe('<MetricGauge>', () => {
  it('classifies low values as ok', () => {
    const { container } = render(MetricGauge, {
      props: { value: 20, kind: 'cpu' },
    });
    expect(container.querySelector('.gauge')).toHaveAttribute('data-state', 'ok');
  });

  it('classifies mid-range values as warn', () => {
    const { container } = render(MetricGauge, {
      props: { value: 75, kind: 'cpu' },
    });
    expect(container.querySelector('.gauge')).toHaveAttribute('data-state', 'warn');
  });

  it('classifies high values as crit', () => {
    const { container } = render(MetricGauge, {
      props: { value: 95, kind: 'cpu' },
    });
    expect(container.querySelector('.gauge')).toHaveAttribute('data-state', 'crit');
  });

  it('uses temperature thresholds (lower) for kind=temp', () => {
    // 75°C is warn for temp but only ok for cpu (which warns at 70%).
    const { container } = render(MetricGauge, {
      props: { value: 75, kind: 'temp' },
    });
    // temp default thresholds: warn=65, crit=80 → 75 is warn.
    expect(container.querySelector('.gauge')).toHaveAttribute('data-state', 'warn');
  });

  it('respects custom thresholds', () => {
    const { container } = render(MetricGauge, {
      props: { value: 50, kind: 'cpu', thresholds: { warn: 40, crit: 60 } },
    });
    expect(container.querySelector('.gauge')).toHaveAttribute('data-state', 'warn');
  });

  it('renders the value with the right unit', () => {
    const { getByText } = render(MetricGauge, {
      props: { value: 42.5, kind: 'cpu' },
    });
    expect(getByText('42.5%')).toBeInTheDocument();
  });

  it('formats temperature without decimals and with °C', () => {
    const { getByText } = render(MetricGauge, {
      props: { value: 65, kind: 'temp' },
    });
    expect(getByText('65°C')).toBeInTheDocument();
  });

  it('omits the value text when showValue=false', () => {
    const { queryByText } = render(MetricGauge, {
      props: { value: 50, kind: 'cpu', showValue: false },
    });
    expect(queryByText('50.0%')).toBeNull();
  });
});
