export enum EventTypes {
  AUTH_STATE_CHANGED = 'auth.state.changed',
  TENANT_SWITCHED = 'tenant.switched',
  FILE_UPLOADED = 'file.uploaded',
  FILE_DELETED = 'file.deleted',
  USER_UPDATED = 'user.updated',
  WORKFLOW_COMPLETED = 'workflow.completed',
  WORKFLOW_FAILED = 'workflow.failed',
  NOTIFICATION_RECEIVED = 'notification.received',
  THEME_CHANGED = 'theme.changed',
  LANGUAGE_CHANGED = 'language.changed'
}

export interface EventPayload {
  [EventTypes.AUTH_STATE_CHANGED]: { user: import('./user').User | null }
  [EventTypes.TENANT_SWITCHED]: { tenant: import('./tenant').Tenant }
  [EventTypes.FILE_UPLOADED]: { fileId: string; fileName: string; size: number }
  [EventTypes.FILE_DELETED]: { fileId: string; fileName: string }
  [EventTypes.USER_UPDATED]: { user: import('./user').User }
  [EventTypes.WORKFLOW_COMPLETED]: { workflowId: string; result: any }
  [EventTypes.WORKFLOW_FAILED]: { workflowId: string; error: string }
  [EventTypes.NOTIFICATION_RECEIVED]: { notification: import('./common').Notification }
  [EventTypes.THEME_CHANGED]: { theme: 'light' | 'dark' | 'system' }
  [EventTypes.LANGUAGE_CHANGED]: { language: string }
}
