import React from 'react'
import ReactDOM from 'react-dom/client'
import { BrowserRouter } from 'react-router-dom'
import { SettingsMicroApp } from './App'

// This file is used for standalone development
const root = ReactDOM.createRoot(document.getElementById('root')!)

root.render(
  <React.StrictMode>
    <BrowserRouter>
      <SettingsMicroApp />
    </BrowserRouter>
  </React.StrictMode>
)
