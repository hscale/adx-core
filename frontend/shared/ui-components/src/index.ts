// ADX CORE - UI Components Library
// Main export file for all shared UI components

// Core Components
export { Button } from './components/Button';
export { Input } from './components/Input';
export { Card } from './components/Card';
export { Modal } from './components/Modal';
export { Alert } from './components/Alert';
export { Spinner } from './components/Spinner';
export { Table } from './components/Table';
export { Tabs } from './components/Tabs';
export { Badge } from './components/Badge';
export { Avatar } from './components/Avatar';
export { Dropdown } from './components/Dropdown';
export { Tooltip } from './components/Tooltip';
export { Progress } from './components/Progress';
export { Switch } from './components/Switch';
export { Checkbox } from './components/Checkbox';
export { Radio } from './components/Radio';
export { Select } from './components/Select';
export { Textarea } from './components/Textarea';
export { DatePicker } from './components/DatePicker';
export { TimePicker } from './components/TimePicker';
export { FileUpload } from './components/FileUpload';
export { Breadcrumb } from './components/Breadcrumb';
export { Pagination } from './components/Pagination';
export { SearchInput } from './components/SearchInput';
export { EmptyState } from './components/EmptyState';
export { ErrorBoundary } from './components/ErrorBoundary';

// Form Components
export { Form } from './components/Form';
export { FormField } from './components/FormField';
export { FormLabel } from './components/FormLabel';
export { FormError } from './components/FormError';

// Layout Components
export { Container } from './components/Container';
export { Grid } from './components/Grid';
export { Stack } from './components/Stack';
export { Flex } from './components/Flex';
export { Divider } from './components/Divider';
export { Spacer } from './components/Spacer';

// Navigation Components
export { Navigation } from './components/Navigation';
export { Sidebar } from './components/Sidebar';
export { Header } from './components/Header';
export { Footer } from './components/Footer';

// Data Display Components
export { DataTable } from './components/DataTable';
export { List } from './components/List';
export { Timeline } from './components/Timeline';
export { Tree } from './components/Tree';
export { Calendar } from './components/Calendar';

// Feedback Components
export { Toast } from './components/Toast';
export { Notification } from './components/Notification';
export { ConfirmDialog } from './components/ConfirmDialog';
export { LoadingOverlay } from './components/LoadingOverlay';

// Design Tokens
export * from './tokens/colors';
export * from './tokens/spacing';
export * from './tokens/typography';
export * from './tokens/shadows';
export * from './tokens/breakpoints';

// Utilities
export * from './utils/cn';
export * from './utils/theme';
export * from './utils/responsive';
export * from './utils/accessibility';

// Hooks
export * from './hooks/useTheme';
export * from './hooks/useResponsive';
export * from './hooks/useLocalStorage';
export * from './hooks/useDebounce';
export * from './hooks/useDisclosure';
export * from './hooks/useKeyboard';

// Types
export * from './types/component';
export * from './types/theme';
export * from './types/size';
export * from './types/variant';

// Theme Provider
export { ThemeProvider } from './providers/ThemeProvider';

// Component Props Types
export type {
  ButtonProps,
  InputProps,
  CardProps,
  ModalProps,
  AlertProps,
  SpinnerProps,
  TableProps,
  TabsProps,
  BadgeProps,
  AvatarProps,
  DropdownProps,
  TooltipProps,
  ProgressProps,
  SwitchProps,
  CheckboxProps,
  RadioProps,
  SelectProps,
  TextareaProps,
  DatePickerProps,
  TimePickerProps,
  FileUploadProps,
  BreadcrumbProps,
  PaginationProps,
  SearchInputProps,
  EmptyStateProps,
  ErrorBoundaryProps,
  FormProps,
  FormFieldProps,
  FormLabelProps,
  FormErrorProps,
  ContainerProps,
  GridProps,
  StackProps,
  FlexProps,
  DividerProps,
  SpacerProps,
  NavigationProps,
  SidebarProps,
  HeaderProps,
  FooterProps,
  DataTableProps,
  ListProps,
  TimelineProps,
  TreeProps,
  CalendarProps,
  ToastProps,
  NotificationProps,
  ConfirmDialogProps,
  LoadingOverlayProps,
} from './types/props';

// Version
export const VERSION = '1.0.0';
