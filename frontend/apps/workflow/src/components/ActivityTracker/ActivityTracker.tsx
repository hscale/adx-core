/**
 * ADX CORE - Activity Tracker Component
 * Real-time monitoring and analytics for workflow activities
 */

import React, { useState, useMemo } from 'react'
import {
  Activity,
  TrendingUp,
  TrendingDown,
  Clock,
  CheckCircle2,
  XCircle,
  AlertTriangle,
  BarChart3,
  PieChart,
  LineChart,
  RefreshCw,
  Calendar,
  Filter,
  Download,
  Eye,
  Zap
} from 'lucide-react'
import { Button, Card, Table } from '@adx-core/ui-components'
import { cn } from '@adx-core/ui-components'
import * as Tabs from '@radix-ui/react-tabs'
import * as Select from '@radix-ui/react-select'
import { formatDistanceToNow, format, subDays, subHours } from 'date-fns'
import {
  LineChart as RechartsLineChart,
  BarChart as RechartsBarChart,
  PieChart as RechartsPieChart,
  Cell,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
  Line,
  Bar,
  Pie
} from 'recharts'
import { useActivityMetrics, useWorkflowMetrics } from '../../hooks/useWorkflows'
import {
  ActivityMetrics,
  MetricTrend,
  ActivityExecutionStatus
} from '../../types/workflow'

interface ActivityTrackerProps {
  workflowId?: string
  showFilters?: boolean
  autoRefresh?: boolean
  refreshInterval?: number
}

interface DateRangeOption {
  label: string
  value: string
  getDates: () => { start: string; end: string }
}

const dateRangeOptions: DateRangeOption[] = [
  {
    label: 'Last Hour',
    value: 'hour',
    getDates: () => ({
      start: subHours(new Date(), 1).toISOString(),
      end: new Date().toISOString()
    })
  },
  {
    label: 'Last 24 Hours',
    value: 'day',
    getDates: () => ({
      start: subDays(new Date(), 1).toISOString(),
      end: new Date().toISOString()
    })
  },
  {
    label: 'Last 7 Days',
    value: 'week',
    getDates: () => ({
      start: subDays(new Date(), 7).toISOString(),
      end: new Date().toISOString()
    })
  },
  {
    label: 'Last 30 Days',
    value: 'month',
    getDates: () => ({
      start: subDays(new Date(), 30).toISOString(),
      end: new Date().toISOString()
    })
  }
]

const statusColors = {
  [ActivityExecutionStatus.COMPLETED]: '#10b981',
  [ActivityExecutionStatus.FAILED]: '#ef4444',
  [ActivityExecutionStatus.STARTED]: '#3b82f6',
  [ActivityExecutionStatus.SCHEDULED]: '#6b7280',
  [ActivityExecutionStatus.TIMED_OUT]: '#f59e0b',
  [ActivityExecutionStatus.CANCELED]: '#9ca3af'
}

export function ActivityTracker({
  workflowId,
  showFilters = true,
  autoRefresh = true,
  refreshInterval = 30000
}: ActivityTrackerProps) {
  const [activeTab, setActiveTab] = useState('overview')
  const [selectedDateRange, setSelectedDateRange] = useState('day')
  const [selectedActivity, setSelectedActivity] = useState<string>('')

  const dateRange = useMemo(() => {
    const option = dateRangeOptions.find(opt => opt.value === selectedDateRange)
    return option?.getDates() || dateRangeOptions[1].getDates()
  }, [selectedDateRange])

  const {
    data: activityMetrics,
    isLoading: isLoadingActivities,
    refetch: refetchActivities
  } = useActivityMetrics(workflowId || '', dateRange)

  const {
    data: workflowMetrics,
    isLoading: isLoadingWorkflow,
    refetch: refetchWorkflow
  } = useWorkflowMetrics(workflowId || '', dateRange)

  const activities = activityMetrics || []
  const metrics = workflowMetrics

  // Filter activities if specific activity is selected
  const filteredActivities = useMemo(() => {
    if (!selectedActivity) return activities
    return activities.filter(activity => activity.activityId === selectedActivity)
  }, [activities, selectedActivity])

  // Calculate summary statistics
  const summaryStats = useMemo(() => {
    const totalExecutions = activities.reduce((sum, activity) => sum + activity.totalExecutions, 0)
    const totalSuccessful = activities.reduce((sum, activity) => sum + activity.successfulExecutions, 0)
    const totalFailed = activities.reduce((sum, activity) => sum + activity.failedExecutions, 0)
    const avgExecutionTime = activities.length > 0
      ? activities.reduce((sum, activity) => sum + activity.averageExecutionTime, 0) / activities.length
      : 0

    const successRate = totalExecutions > 0 ? (totalSuccessful / totalExecutions) * 100 : 0
    const errorRate = totalExecutions > 0 ? (totalFailed / totalExecutions) * 100 : 0

    return {
      totalExecutions,
      successRate,
      errorRate,
      avgExecutionTime,
      totalActivities: activities.length
    }
  }, [activities])

  // Prepare chart data
  const statusDistributionData = useMemo(() => {
    const statusCounts = activities.reduce((acc, activity) => {
      acc.successful += activity.successfulExecutions
      acc.failed += activity.failedExecutions
      return acc
    }, { successful: 0, failed: 0 })

    return [
      { name: 'Successful', value: statusCounts.successful, color: statusColors[ActivityExecutionStatus.COMPLETED] },
      { name: 'Failed', value: statusCounts.failed, color: statusColors[ActivityExecutionStatus.FAILED] }
    ]
  }, [activities])

  const performanceData = useMemo(() => {
    return activities.map(activity => ({
      name: activity.activityName,
      executionTime: activity.averageExecutionTime,
      throughput: activity.throughput,
      errorRate: activity.errorRate * 100
    }))
  }, [activities])

  const trendsData = useMemo(() => {
    if (!metrics?.trends) return []

    return metrics.trends.map(trend => ({
      timestamp: format(new Date(trend.timestamp), 'MMM dd HH:mm'),
      executions: trend.metric === 'executions' ? trend.value : 0,
      duration: trend.metric === 'duration' ? trend.value : 0,
      throughput: trend.metric === 'throughput' ? trend.value : 0
    })).slice(0, 20) // Last 20 data points
  }, [metrics])

  const formatDuration = (ms: number) => {
    if (ms < 1000) return `${Math.round(ms)}ms`
    const seconds = ms / 1000
    if (seconds < 60) return `${seconds.toFixed(1)}s`
    const minutes = seconds / 60
    return `${minutes.toFixed(1)}m`
  }

  const renderMetricCard = (
    title: string,
    value: string | number,
    icon: React.ReactNode,
    trend?: number,
    subtitle?: string
  ) => (
    <Card className="p-4">
      <div className="flex items-center justify-between">
        <div>
          <p className="text-sm text-gray-600">{title}</p>
          <p className="text-2xl font-semibold">{value}</p>
          {subtitle && <p className="text-xs text-gray-500">{subtitle}</p>}
        </div>
        <div className="flex flex-col items-end">
          <div className="p-2 bg-blue-100 rounded-lg">
            {icon}
          </div>
          {trend !== undefined && (
            <div className={cn(
              'flex items-center gap-1 text-xs mt-2',
              trend > 0 ? 'text-green-600' : trend < 0 ? 'text-red-600' : 'text-gray-500'
            )}>
              {trend > 0 ? <TrendingUp className="h-3 w-3" /> :
               trend < 0 ? <TrendingDown className="h-3 w-3" /> : null}
              {Math.abs(trend).toFixed(1)}%
            </div>
          )}
        </div>
      </div>
    </Card>
  )

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-4">
          <h2 className="text-xl font-semibold">Activity Monitoring</h2>
          {workflowId && (
            <span className="text-sm text-gray-500">
              Workflow: {workflowId}
            </span>
          )}
        </div>
        <div className="flex items-center gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={() => {
              refetchActivities()
              refetchWorkflow()
            }}
          >
            <RefreshCw className="h-4 w-4 mr-2" />
            Refresh
          </Button>
          <Button variant="outline" size="sm">
            <Download className="h-4 w-4 mr-2" />
            Export
          </Button>
        </div>
      </div>

      {/* Filters */}
      {showFilters && (
        <div className="flex items-center gap-4">
          <Select.Root value={selectedDateRange} onValueChange={setSelectedDateRange}>
            <Select.Trigger className="inline-flex items-center justify-center rounded px-3 py-2 text-sm bg-white border border-gray-300 hover:bg-gray-50">
              <Calendar className="h-4 w-4 mr-2" />
              <Select.Value />
            </Select.Trigger>
            <Select.Portal>
              <Select.Content className="overflow-hidden bg-white rounded-md border shadow-lg">
                {dateRangeOptions.map(option => (
                  <Select.Item
                    key={option.value}
                    value={option.value}
                    className="flex items-center px-3 py-2 text-sm cursor-pointer hover:bg-gray-50"
                  >
                    <Select.ItemText>{option.label}</Select.ItemText>
                  </Select.Item>
                ))}
              </Select.Content>
            </Select.Portal>
          </Select.Root>

          <Select.Root value={selectedActivity} onValueChange={setSelectedActivity}>
            <Select.Trigger className="inline-flex items-center justify-center rounded px-3 py-2 text-sm bg-white border border-gray-300 hover:bg-gray-50">
              <Filter className="h-4 w-4 mr-2" />
              <Select.Value placeholder="All Activities" />
            </Select.Trigger>
            <Select.Portal>
              <Select.Content className="overflow-hidden bg-white rounded-md border shadow-lg">
                <Select.Item value="" className="flex items-center px-3 py-2 text-sm cursor-pointer hover:bg-gray-50">
                  <Select.ItemText>All Activities</Select.ItemText>
                </Select.Item>
                {activities.map(activity => (
                  <Select.Item
                    key={activity.activityId}
                    value={activity.activityId}
                    className="flex items-center px-3 py-2 text-sm cursor-pointer hover:bg-gray-50"
                  >
                    <Select.ItemText>{activity.activityName}</Select.ItemText>
                  </Select.Item>
                ))}
              </Select.Content>
            </Select.Portal>
          </Select.Root>
        </div>
      )}

      {/* Summary Cards */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-5 gap-4">
        {renderMetricCard(
          'Total Executions',
          summaryStats.totalExecutions.toLocaleString(),
          <Activity className="h-5 w-5 text-blue-600" />
        )}
        {renderMetricCard(
          'Success Rate',
          `${summaryStats.successRate.toFixed(1)}%`,
          <CheckCircle2 className="h-5 w-5 text-green-600" />
        )}
        {renderMetricCard(
          'Error Rate',
          `${summaryStats.errorRate.toFixed(1)}%`,
          <XCircle className="h-5 w-5 text-red-600" />
        )}
        {renderMetricCard(
          'Avg Duration',
          formatDuration(summaryStats.avgExecutionTime),
          <Clock className="h-5 w-5 text-orange-600" />
        )}
        {renderMetricCard(
          'Active Activities',
          summaryStats.totalActivities.toString(),
          <Zap className="h-5 w-5 text-purple-600" />
        )}
      </div>

      {/* Tabs */}
      <Tabs.Root value={activeTab} onValueChange={setActiveTab}>
        <Tabs.List className="flex border-b">
          <Tabs.Trigger
            value="overview"
            className="px-4 py-2 border-b-2 border-transparent data-[state=active]:border-blue-500 data-[state=active]:text-blue-600"
          >
            Overview
          </Tabs.Trigger>
          <Tabs.Trigger
            value="performance"
            className="px-4 py-2 border-b-2 border-transparent data-[state=active]:border-blue-500 data-[state=active]:text-blue-600"
          >
            Performance
          </Tabs.Trigger>
          <Tabs.Trigger
            value="trends"
            className="px-4 py-2 border-b-2 border-transparent data-[state=active]:border-blue-500 data-[state=active]:text-blue-600"
          >
            Trends
          </Tabs.Trigger>
          <Tabs.Trigger
            value="activities"
            className="px-4 py-2 border-b-2 border-transparent data-[state=active]:border-blue-500 data-[state=active]:text-blue-600"
          >
            Activities
          </Tabs.Trigger>
        </Tabs.List>

        {/* Overview Tab */}
        <Tabs.Content value="overview" className="mt-6">
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
            {/* Status Distribution */}
            <Card className="p-4">
              <h3 className="text-lg font-medium mb-4">Execution Status Distribution</h3>
              <ResponsiveContainer width="100%" height={250}>
                <RechartsPieChart>
                  <Pie
                    data={statusDistributionData}
                    cx="50%"
                    cy="50%"
                    outerRadius={80}
                    dataKey="value"
                    label={({ name, percent }) => `${name} (${(percent * 100).toFixed(0)}%)`}
                  >
                    {statusDistributionData.map((entry, index) => (
                      <Cell key={`cell-${index}`} fill={entry.color} />
                    ))}
                  </Pie>
                  <Tooltip />
                </RechartsPieChart>
              </ResponsiveContainer>
            </Card>

            {/* Top Activities by Execution Time */}
            <Card className="p-4">
              <h3 className="text-lg font-medium mb-4">Activities by Execution Time</h3>
              <ResponsiveContainer width="100%" height={250}>
                <RechartsBarChart data={performanceData.slice(0, 10)}>
                  <CartesianGrid strokeDasharray="3 3" />
                  <XAxis
                    dataKey="name"
                    angle={-45}
                    textAnchor="end"
                    height={100}
                    fontSize={12}
                  />
                  <YAxis />
                  <Tooltip
                    formatter={(value: number) => [formatDuration(value), 'Avg Duration']}
                  />
                  <Bar dataKey="executionTime" fill="#3b82f6" />
                </RechartsBarChart>
              </ResponsiveContainer>
            </Card>
          </div>
        </Tabs.Content>

        {/* Performance Tab */}
        <Tabs.Content value="performance" className="mt-6">
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
            {/* Throughput vs Error Rate */}
            <Card className="p-4">
              <h3 className="text-lg font-medium mb-4">Throughput vs Error Rate</h3>
              <ResponsiveContainer width="100%" height={300}>
                <RechartsBarChart data={performanceData}>
                  <CartesianGrid strokeDasharray="3 3" />
                  <XAxis
                    dataKey="name"
                    angle={-45}
                    textAnchor="end"
                    height={100}
                    fontSize={12}
                  />
                  <YAxis yAxisId="left" />
                  <YAxis yAxisId="right" orientation="right" />
                  <Tooltip />
                  <Legend />
                  <Bar yAxisId="left" dataKey="throughput" fill="#10b981" name="Throughput (req/min)" />
                  <Bar yAxisId="right" dataKey="errorRate" fill="#ef4444" name="Error Rate (%)" />
                </RechartsBarChart>
              </ResponsiveContainer>
            </Card>

            {/* Performance Metrics Table */}
            <Card className="p-4">
              <h3 className="text-lg font-medium mb-4">Performance Summary</h3>
              <div className="max-h-80 overflow-auto">
                <Table>
                  <Table.Header>
                    <Table.Row>
                      <Table.Head>Activity</Table.Head>
                      <Table.Head>Executions</Table.Head>
                      <Table.Head>Avg Duration</Table.Head>
                      <Table.Head>Throughput</Table.Head>
                      <Table.Head>Error Rate</Table.Head>
                    </Table.Row>
                  </Table.Header>
                  <Table.Body>
                    {filteredActivities
                      .sort((a, b) => b.throughput - a.throughput)
                      .map((activity) => (
                        <Table.Row key={activity.activityId}>
                          <Table.Cell className="font-medium">
                            {activity.activityName}
                          </Table.Cell>
                          <Table.Cell>{activity.totalExecutions}</Table.Cell>
                          <Table.Cell>{formatDuration(activity.averageExecutionTime)}</Table.Cell>
                          <Table.Cell>{activity.throughput.toFixed(1)}/min</Table.Cell>
                          <Table.Cell>
                            <span className={cn(
                              'px-2 py-1 rounded-full text-xs',
                              activity.errorRate > 0.1 ? 'bg-red-100 text-red-800' :
                              activity.errorRate > 0.05 ? 'bg-yellow-100 text-yellow-800' :
                              'bg-green-100 text-green-800'
                            )}>
                              {(activity.errorRate * 100).toFixed(1)}%
                            </span>
                          </Table.Cell>
                        </Table.Row>
                      ))}
                  </Table.Body>
                </Table>
              </div>
            </Card>
          </div>
        </Tabs.Content>

        {/* Trends Tab */}
        <Tabs.Content value="trends" className="mt-6">
          <Card className="p-4">
            <h3 className="text-lg font-medium mb-4">Execution Trends</h3>
            <ResponsiveContainer width="100%" height={400}>
              <RechartsLineChart data={trendsData}>
                <CartesianGrid strokeDasharray="3 3" />
                <XAxis dataKey="timestamp" />
                <YAxis yAxisId="left" />
                <YAxis yAxisId="right" orientation="right" />
                <Tooltip />
                <Legend />
                <Line
                  yAxisId="left"
                  type="monotone"
                  dataKey="executions"
                  stroke="#3b82f6"
                  strokeWidth={2}
                  name="Executions"
                />
                <Line
                  yAxisId="right"
                  type="monotone"
                  dataKey="duration"
                  stroke="#ef4444"
                  strokeWidth={2}
                  name="Avg Duration (ms)"
                />
                <Line
                  yAxisId="left"
                  type="monotone"
                  dataKey="throughput"
                  stroke="#10b981"
                  strokeWidth={2}
                  name="Throughput"
                />
              </RechartsLineChart>
            </ResponsiveContainer>
          </Card>
        </Tabs.Content>

        {/* Activities Tab */}
        <Tabs.Content value="activities" className="mt-6">
          <Card>
            <div className="p-4 border-b">
              <h3 className="text-lg font-medium">Activity Details</h3>
            </div>
            <Table>
              <Table.Header>
                <Table.Row>
                  <Table.Head>Activity Name</Table.Head>
                  <Table.Head>Total Executions</Table.Head>
                  <Table.Head>Success Rate</Table.Head>
                  <Table.Head>Avg Duration</Table.Head>
                  <Table.Head>Throughput</Table.Head>
                  <Table.Head>Last Execution</Table.Head>
                  <Table.Head>Actions</Table.Head>
                </Table.Row>
              </Table.Header>
              <Table.Body>
                {filteredActivities.map((activity) => (
                  <Table.Row key={activity.activityId}>
                    <Table.Cell>
                      <div>
                        <div className="font-medium">{activity.activityName}</div>
                        <div className="text-sm text-gray-500">{activity.activityId}</div>
                      </div>
                    </Table.Cell>
                    <Table.Cell>{activity.totalExecutions.toLocaleString()}</Table.Cell>
                    <Table.Cell>
                      <span className={cn(
                        'px-2 py-1 rounded-full text-xs',
                        activity.errorRate < 0.05 ? 'bg-green-100 text-green-800' :
                        activity.errorRate < 0.1 ? 'bg-yellow-100 text-yellow-800' :
                        'bg-red-100 text-red-800'
                      )}>
                        {((1 - activity.errorRate) * 100).toFixed(1)}%
                      </span>
                    </Table.Cell>
                    <Table.Cell>{formatDuration(activity.averageExecutionTime)}</Table.Cell>
                    <Table.Cell>{activity.throughput.toFixed(1)}/min</Table.Cell>
                    <Table.Cell>
                      {activity.lastExecution ?
                        formatDistanceToNow(new Date(activity.lastExecution), { addSuffix: true }) :
                        'Never'
                      }
                    </Table.Cell>
                    <Table.Cell>
                      <Button variant="ghost" size="sm">
                        <Eye className="h-4 w-4" />
                      </Button>
                    </Table.Cell>
                  </Table.Row>
                ))}
              </Table.Body>
            </Table>
          </Card>
        </Tabs.Content>
      </Tabs.Root>
    </div>
  )
}

export default ActivityTracker
