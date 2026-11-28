
# Azure DevOps — Work Item Protocol

When starting work on an Azure DevOps work item (User Story, Task, Bug, etc.):

1. **Set the work item to Active** before writing any code.
   - Use the Azure DevOps CLI: `az boards work-item update --id <id> --state "Active"`.
2. **Ask the user for the Original Estimate (hours)** for that work item, then record it in Azure DevOps.
   - Set it with: `az boards work-item update --id <id> --fields "Microsoft.VSTS.Scheduling.OriginalEstimate=<hours>"`.
   - Do not guess the estimate — always ask the user first.
3. Only after the item is Active and the estimate is recorded, begin the implementation.

Apply this every time work on a new work item begins, unless the user explicitly says to skip it.
