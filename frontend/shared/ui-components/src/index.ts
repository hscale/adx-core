/**
 * ADX CORE UI Components
 * Enterprise-grade design system for multi-tenant applications
 */

// Core Components
export { Button, buttonVariants, type ButtonProps } from "./components/Button"
export { Input, inputVariants, type InputProps } from "./components/Input"
export { Card, type CardProps } from "./components/Card"
export { Modal, type ModalProps } from "./components/Modal"
export { Table, type TableProps } from "./components/Table"

// Design Tokens
export { colors, semanticColors, darkColors, type ColorScale, type SemanticColors, type DarkColors } from "./tokens/colors"

// Utilities
export { cn } from "./utils/cn"

// Re-export commonly used types
export type { VariantProps } from "class-variance-authority"
