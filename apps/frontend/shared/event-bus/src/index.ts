import type { EventTypes, EventPayload } from '@adx-core/shared-types'

export type EventHandler<T = any> = (payload: T) => void

export interface EventBus {
  emit<K extends EventTypes>(event: K, payload: EventPayload[K]): void
  on<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): () => void
  off<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): void
  once<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): void
  clear(): void
}

class EventBusImpl implements EventBus {
  private listeners: Map<EventTypes, Set<EventHandler>> = new Map()

  emit<K extends EventTypes>(event: K, payload: EventPayload[K]): void {
    const handlers = this.listeners.get(event)

    if (handlers) {
      handlers.forEach(handler => {
        try {
          handler(payload)
        } catch (error) {
          console.error(`[EventBus] Error in handler for ${event}:`, error)
        }
      })
    }
  }

  on<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): () => void {
    if (!this.listeners.has(event)) {
      this.listeners.set(event, new Set())
    }

    this.listeners.get(event)!.add(handler)

    return () => this.off(event, handler)
  }

  off<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): void {
    const handlers = this.listeners.get(event)
    if (handlers) {
      handlers.delete(handler)
      if (handlers.size === 0) {
        this.listeners.delete(event)
      }
    }
  }

  once<K extends EventTypes>(event: K, handler: EventHandler<EventPayload[K]>): void {
    const onceHandler = (payload: EventPayload[K]) => {
      handler(payload)
      this.off(event, onceHandler)
    }
    this.on(event, onceHandler)
  }

  clear(): void {
    this.listeners.clear()
  }
}

export const eventBus: EventBus = new EventBusImpl()
