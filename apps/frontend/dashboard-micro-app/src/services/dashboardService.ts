import axios from 'axios'

const BFF_BASE_URL = process.env.NODE_ENV === 'development'
  ? 'http://localhost:4006' // Extract last digit for BFF port
  : '/api'

const api = axios.create({
  baseURL: BFF_BASE_URL,
  timeout: 10000,
})

// Add request interceptor for auth token
api.interceptors.request.use((config) => {
  const token = localStorage.getItem('auth_token')
  if (token) {
    config.headers.Authorization = `Bearer ${token}`
  }
  return config
})

export const dashboardService = {
  // Add your service methods here
  async getHealth() {
    const response = await api.get('/health')
    return response.data
  },
}
