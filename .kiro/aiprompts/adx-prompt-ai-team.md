You want me to act as a **prompt engineer** and break down the provided "AI Code Team Lead and Project Manager" prompt into a series of smaller, more manageable prompts. This is a great approach for guiding a large language model through a complex task step-by-step.

Here's the breakdown, with each step formulated as a standalone prompt.

---

### Step 1: Define Missing Components

This prompt focuses exclusively on the initial analysis and definition phase.

> **Prompt:** "You are an AI Code Team Lead and Project Manager. Your first task is to define all the missing components for a new platform, called ADX CORE, to reach an MVP (Minimum Viable Product) foundation state. You have an unlimited team of AI developers at your disposal.
>
> Analyze the platform's architecture and identify all required backend and frontend components that are currently missing.
>
> Your response should be structured as follows:
>
> 1.  **Backend Components:**
>     * List every missing backend service, API endpoint, or database schema.
>     * For each item, provide a brief, clear description of its function.
>
> 2.  **Frontend Components:**
>     * List every missing frontend component, UI element, or data-fetching logic.
>     * For each item, provide a brief, clear description of its function.
>
> Ensure your list is strictly based on the components needed to complete the ADX CORE platform's MVP foundation."

---

### Step 2: Create Project Structure and Manuals

This prompt takes the output from the previous step and uses it to build the project's foundation. It separates the project setup from the actual coding.

> **Prompt:** "You have now defined all the missing components for the ADX CORE platform. Your next task is to prepare the project for your AI development teams.
>
> 1.  **Create a Folder Structure:** Generate a pre-structured set of folders for both the backend and frontend. The folders should be logically organized (e.g., `/backend/services`, `/frontend/components`).
>
> 2.  **Generate Manuals:** Create a separate markdown-formatted manual for each development team. Each manual should be concise and contain the following sections:
>     * **Team Objective:** A specific, concise goal for the team (e.g., "Implement the user authentication service").
>     * **Required Components:** A list of the specific components from the previous step that this team is responsible for building.
>     * **Code Guidelines:** Basic instructions on the programming language, framework, and architectural patterns to follow.
>     * **File Paths:** The exact file paths within the pre-structured folders where the team's code should be written.
>
> Your response should first provide the full folder structure, followed by the complete manuals for each team."

---

### Step 3: Generate Empty Code Files

This final prompt takes the project structure and manuals from the previous step and begins the development process by generating the necessary files. This is the "starting the coding" part.

> **Prompt:** "You have successfully created the project folder structure and the manuals for your AI development teams. Now, you will begin the implementation phase by generating the empty code files.
>
> For each file path specified in the manuals, generate an empty code file. The files should be correctly named and located within the folder structure you defined. These files should be ready for the AI developers to fill in the implementation details.
>
> Your response should provide the complete folder structure with the newly generated, empty files."

Given the detailed and extensive folder structure provided, splitting the coding phase into a very granular, step-by-step process is the most effective approach. This will allow the AI to focus on one specific part of the codebase at a time, ensuring accuracy and completeness for each component.

Here is a new, highly detailed set of prompts, broken down by individual micro-service and micro-frontend, following the structure of the `folder-structure.md` file.

---

### Step 4: Implement Backend - Auth Service

This prompt focuses on the entire authentication backend service.

> **Prompt:** "You are the AI Backend Team. Your first task is to implement the **auth-service** based on the provided folder structure and a Temporal-First Architecture.
>
> 1.  **Objective:** Implement all code within the `backend/services/auth-service/` directory. This includes the request handlers, data models, business logic, database layer, and all Temporal workflows and activities related to user authentication, onboarding, password resets, and session management.
> 2.  **Required Components:** Create the code for all files listed under `backend/services/auth-service/src/`, including `handlers/`, `models/`, `services/`, `repositories/`, `workflows/`, `activities/`, `middleware/`, `config/`, and `main.rs`.
> 3.  **Adhere to Guidelines:** Ensure the implementation follows the principles of Temporal-First Architecture, utilizing workflows for durable business logic.
>
> Your response should contain only the complete, functional code for the entire `auth-service`. Do not include any other text or explanation."

---

### Step 5: Implement Backend - Workflow Service

This prompt moves on to the central orchestrator service.

> **Prompt:** "You have completed the `auth-service`. Your next task is to implement the **workflow-service**, which acts as the central Temporal workflow orchestrator.
>
> 1.  **Objective:** Implement all code within the `backend/services/workflow-service/` directory. This includes the workflow management API, models, services, and all core business workflows for user management, file processing, tenant operations, and system maintenance.
> 2.  **Required Components:** Create the code for all files listed under `backend/services/workflow-service/src/`, including `handlers/`, `models/`, `services/`, `repositories/`, `workflows/`, `activities/`, `templates/`, `temporal/`, and `main.rs`.
> 3.  **Adhere to Guidelines:** Focus on creating the orchestration logic as described in the provided structure, ensuring it aligns with Temporal integration patterns.
>
> Your response should contain only the complete, functional code for the entire `workflow-service`. Do not include any other text or explanation."

---

### Step 6: Implement Backend - File Service

This prompt addresses the file management service.

> **Prompt:** "You have completed the `workflow-service`. Your next task is to implement the **file-service**, which handles file management and integrates with workflows.
>
> 1.  **Objective:** Implement all code within the `backend/services/file-service/` directory. This includes file CRUD and upload endpoints, file metadata models, business logic, persistence, and workflows for upload processing, virus scanning, and thumbnail generation.
> 2.  **Required Components:** Create the code for all files listed under `backend/services/file-service/src/`, including `handlers/`, `models/`, `services/`, `repositories/`, `workflows/`, `activities/`, `storage/`, `processors/`, and `main.rs`.
> 3.  **Adhere to Guidelines:** The implementation should include abstractions for different storage providers (e.g., local and S3).
>
> Your response should contain only the complete, functional code for the entire `file-service`. Do not include any other text or explanation."

---

### Step 7: Implement Backend - Tenant Service and API Gateway

This prompt combines the remaining backend services.

> **Prompt:** "You have completed the core backend services. Your next task is to implement the **tenant-service** and the **api-gateway**.
>
> 1.  **Objective:** Implement all code for both services within their respective directories: `backend/services/tenant-service/` and `backend/services/api-gateway/`.
> 2.  **Required Components for Tenant Service:** Create the code for the handlers, models, services, repositories, and workflows for multi-tenant management (e.g., tenant provisioning, user invitation, billing).
> 3.  **Required Components for API Gateway:** Implement the request routing, rate-limiting, authentication middleware, and service discovery logic.
> 4.  **Adhere to Guidelines:** Ensure the gateway correctly routes requests to the appropriate services and applies security middleware.
>
> Your response should contain only the complete, functional code for both the `tenant-service` and the `api-gateway`. Developing Docs: Please read docs for development /file /Volumes/T7Shield/Works2025/adx-core-ai/docs/development .Do not include any other text or explanation."

---

### Step 8: Implement Frontend - Shell and Auth Micro-frontends

This prompt begins the frontend implementation by focusing on the core shell and the authentication micro-frontend.

> **Prompt:** "You are the AI Frontend Team. Your first task is to implement the **shell** and **auth** micro-frontends based on the provided folder structure.Developing Docs: Please read docs for development /file /Volumes/T7Shield/Works2025/adx-core-ai/docs/development .
>
> 1.  **Objective:** Implement all code within the `frontend/apps/shell/` and `frontend/apps/auth/` directories.
> 2.  **Required Components for Shell:** Create the main application layout, global navigation, authentication guards, and the core `App.tsx` and `main.tsx` files.
> 3.  **Required Components for Auth:** Build the UI components for login, registration, and password reset, as well as the pages and services to interact with the backend authentication API.
> 4.  **Adhere to Guidelines:** Ensure both micro-frontends are configured for Module Federation and use the shared libraries for UI components, state management, and API clients.
>
> Your response should contain only the complete, functional code for both the `shell` and `auth` micro-frontends. Do not include any other text or explanation."

---

### Step 9: Implement Frontend - Workflow, File, and Tenant Micro-frontends

This prompt completes the frontend development by implementing the remaining micro-frontends.

> **Prompt:** "You have successfully implemented the shell and authentication micro-frontends. Your next task is to implement the **workflow**, **file**, and **tenant** micro-frontends.Developing Docs: Please read docs for development /file /Volumes/T7Shield/Works2025/adx-core-ai/docs/development .
>
> 1.  **Objective:** Implement all code within the `frontend/apps/workflow/`, `frontend/apps/file/`, and `frontend/apps/tenant/` directories.
> 2.  **Required Components for Workflow:** Build the UI for workflow listing, execution viewing, and template management, including the corresponding hooks and API services.
> 3.  **Required Components for File:** Create the file browser, uploader, preview, and sharing components, along with their related pages, hooks, and services.
> 4.  **Required Components for Tenant:** Implement the UI for tenant settings, user management, and billing, including the necessary components, pages, hooks, and services.
>
> Your response should contain only the complete, functional code for the `workflow`, `file`, and `tenant` micro-frontends. Do not include any other text or explanation."

---

### Step 10: Implement Shared Libraries

This prompt addresses the common libraries used by all services and micro-frontends.

> **Prompt:** "You have implemented all the micro-services and micro-frontends. Your final coding task is to implement the **shared libraries** for both the backend and frontend.Developing Docs: Please read docs for development /file /Volumes/T7Shield/Works2025/adx-core-ai/docs/development .
>
> 1.  **Objective:** Implement all code within the `shared/` directory for both the backend and frontend.
> 2.  **Required Components for Backend:** Create the code for common types, Temporal utilities, database utilities, authentication utilities, and configuration management.
> 3.  **Required Components for Frontend:** Build the core UI design system (`ui-components`), the type-safe API client, global state management (`state`), the event bus for micro-frontend communication, and the shared TypeScript types.
> 4.  **Adhere to Guidelines:** Ensure these libraries are reusable, well-defined, and fully support the functionalities required by the services and micro-frontends you've already created.
>
> Your response should contain only the complete, functional code for all shared libraries, organized by their respective `backend/shared/` and `frontend/shared/` directories. Do not include any other text or explanation."

---

### Step 11: Final Integration, Testing, and Documentation

This prompt serves as the final step to tie everything together.

> **Prompt:** "You have successfully generated the complete codebase for the ADX CORE platform's MVP foundation. Your final task is to act as the AI Code Team Lead to **integrate, test, and document the entire project**.
>
> 1.  **Integration & Infrastructure:** Generate the `docker-compose.yml`, `Makefile`, and the scripts under `scripts/` and `infrastructure/local/` to allow for a seamless local development experience.
> 2.  **Testing:** Generate the sample test code for unit, integration, and end-to-end tests based on the `tests/` folder structure.
> 3.  **Documentation:** Generate the content for the `docs/` directory, including the MVP setup guide, API documentation, and architecture overview.
> 4.  **Final Summary:** Provide a final summary that confirms all components are in place, the local environment is configured, and the project is ready to run and be tested.
>
> Your response should contain all the files and content described above, followed by the final summary."
