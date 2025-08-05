import { getCLS, getFID, getFCP, getLCP, getTTFB, type Metric } from 'web-vitals'

export class PerformanceMonitor {
  private microFrontendName: string
  private startTime: number

  constructor(microFrontendName: string) {
    this.microFrontendName = microFrontendName
    this.startTime = performance.now()
    this.initializeMetrics()
  }

  private initializeMetrics() {
    getCLS(this.onMetric.bind(this, 'CLS'))
    getFID(this.onMetric.bind(this, 'FID'))
    getFCP(this.onMetric.bind(this, 'FCP'))
    getLCP(this.onMetric.bind(this, 'LCP'))
    getTTFB(this.onMetric.bind(this, 'TTFB'))
  }

  private onMetric(name: string, metric: Metric) {
    this.sendMetric(name, metric.value)
  }

  private sendMetric(name: string, value: number) {
    const metric = {
      name,
      value,
      microFrontend: this.microFrontendName,
      timestamp: Date.now(),
      url: window.location.href,
    }

    fetch('/api/monitoring/metrics', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(metric),
    }).catch(console.error)

    if (process.env.NODE_ENV === 'development') {
      console.log(`[Performance] ${this.microFrontendName} - ${name}:`, value)
    }
  }
}
