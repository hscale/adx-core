/**
 * ADX CORE - Workflows Page
 * Main page for workflow management and overview
 */

import React, { useState } from 'react'
import { Plus, Search, Filter, BarChart3, Activity } from 'lucide-react'
import { Button, Card } from '@adx-core/ui-components'
import WorkflowList from '../components/WorkflowList'
import ExecutionViewer from '../components/ExecutionViewer'
import ActivityTracker from '../components/ActivityTracker'
import { Workflow, WorkflowExecution } from '../types/workflow'

export function WorkflowsPage() {
  const [selectedWorkflow, setSelectedWorkflow] = useState<Workflow | null>(null)
  const [selectedExecution, setSelectedExecution] = useState<{
    workflowId: string
    runId: string
  } | null>(null)
  const [showCreateDialog, setShowCreateDialog] = useState(false)
  const [activeView, setActiveView] = useState<'list' | 'execution' | 'metrics'>('list')

  const handleWorkflowSelect = (workflow: Workflow) => {
    setSelectedWorkflow(workflow)
    setSelectedExecution(null)
    setActiveView('list')
  }

  const handleExecutionSelect = (workflowId: string, runId: string) => {
    setSelectedExecution({ workflowId, runId })
    setActiveView('execution')
  }

  const handleCreateWorkflow = () => {
    setShowCreateDialog(true)
  }

  const handleCloseExecution = () => {
    setSelectedExecution(null)
    setActiveView('list')
  }

  const renderMainContent = () => {
    switch (activeView) {
      case 'execution':
        if (!selectedExecution) return null
        return (
          <ExecutionViewer
            workflowId={selectedExecution.workflowId}
            runId={selectedExecution.runId}
            onClose={handleCloseExecution}
          />
        )

      case 'metrics':
        return (
          <ActivityTracker
            workflowId={selectedWorkflow?.id}
            showFilters={true}
            autoRefresh={true}
          />
        )

      default:
        return (
          <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
            {/* Workflow List */}
            <div className="lg:col-span-2">
              <WorkflowList
                onWorkflowSelect={handleWorkflowSelect}
                onCreateWorkflow={handleCreateWorkflow}
                selectedWorkflowId={selectedWorkflow?.id}
                showActions={true}
              />
            </div>

            {/* Sidebar */}
            <div className="space-y-6">
              {/* Quick Stats */}
              <Card className="p-4">
                <h3 className="text-lg font-medium mb-4">Quick Stats</h3>
                <div className="space-y-3">
                  <div className="flex items-center justify-between">
                    <span className="text-sm text-gray-600">Active Workflows</span>
                    <span className="font-medium">12</span>
                  </div>
                  <div className="flex items-center justify-between">
                    <span className="text-sm text-gray-600">Running Executions</span>
                    <span className="font-medium">8</span>
                  </div>
                  <div className="flex items-center justify-between">
                    <span className="text-sm text-gray-600">Success Rate</span>
                    <span className="font-medium text-green-600">98.5%</span>
                  </div>
                  <div className="flex items-center justify-between">
                    <span className="text-sm text-gray-600">Avg Duration</span>
                    <span className="font-medium">2.3m</span>
                  </div>
                </div>
              </Card>

              {/* Recent Activity */}
              <Card className="p-4">
                <h3 className="text-lg font-medium mb-4">Recent Activity</h3>
                <div className="space-y-3">
                  <div className="flex items-center gap-3">
                    <div className="w-2 h-2 bg-green-500 rounded-full"></div>
                    <div className="flex-1 min-w-0">
                      <p className="text-sm font-medium truncate">User Onboarding completed</p>
                      <p className="text-xs text-gray-500">2 minutes ago</p>
                    </div>
                  </div>
                  <div className="flex items-center gap-3">
                    <div className="w-2 h-2 bg-blue-500 rounded-full"></div>
                    <div className="flex-1 min-w-0">
                      <p className="text-sm font-medium truncate">Data Processing started</p>
                      <p className="text-xs text-gray-500">5 minutes ago</p>
                    </div>
                  </div>
                  <div className="flex items-center gap-3">
                    <div className="w-2 h-2 bg-red-500 rounded-full"></div>
                    <div className="flex-1 min-w-0">
                      <p className="text-sm font-medium truncate">Email Campaign failed</p>
                      <p className="text-xs text-gray-500">8 minutes ago</p>
                    </div>
                  </div>
                </div>
              </Card>

              {/* Actions */}
              {selectedWorkflow && (
                <Card className="p-4">
                  <h3 className="text-lg font-medium mb-4">Workflow Actions</h3>
                  <div className="space-y-2">
                    <Button
                      variant="outline"
                      className="w-full justify-start"
                      onClick={() => handleExecutionSelect(selectedWorkflow.id, 'latest')}
                    >
                      <Activity className="h-4 w-4 mr-2" />
                      View Executions
                    </Button>
                    <Button
                      variant="outline"
                      className="w-full justify-start"
                      onClick={() => setActiveView('metrics')}
                    >
                      <BarChart3 className="h-4 w-4 mr-2" />
                      View Metrics
                    </Button>
                  </div>
                </Card>
              )}
            </div>
          </div>
        )
    }
  }

  return (
    <div className="space-y-6">
      {/* Page Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Workflows</h1>
          <p className="text-gray-600">Manage and monitor your workflow processes</p>
        </div>
        <div className="flex items-center gap-2">
          {activeView !== 'list' && (
            <Button
              variant="outline"
              onClick={() => {
                setActiveView('list')
                setSelectedExecution(null)
              }}
            >
              Back to List
            </Button>
          )}
          {selectedWorkflow && activeView === 'list' && (
            <>
              <Button
                variant="outline"
                onClick={() => setActiveView('metrics')}
              >
                <BarChart3 className="h-4 w-4 mr-2" />
                Metrics
              </Button>
            </>
          )}
        </div>
      </div>

      {/* Main Content */}
      {renderMainContent()}
    </div>
  )
}

export default WorkflowsPage
