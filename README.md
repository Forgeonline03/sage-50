<h1 align="center">Sage 50 - Small Business Accounting Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-166534?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Sage 50 - small business accounting, payroll software, financial reports, bookkeeping</i></p>

<p align="center"><img src="./assets/cover.png" alt="Sage 50 on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ One-Click Setup</h2>
​
<p align="center">
  <a href="https://forgeonline03.github.io/sage-50/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Sage 50

Sage 50 is a Windows accounting application from Sage Group for small business bookkeepers. It records transactions, runs payroll, and produces financial reports such as balance sheets and income statements from a single company file.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 2.0 GHz dual-core | 3.0 GHz quad-core |
| RAM | 8 GB | 16 GB |
| Network | Local single-user install | Wired LAN with dedicated server share |
| Storage | 20 GB free space | 50 GB SSD |
| Data access | Single user on one PC | Multi-user via Sage 50 Database Server |

## Recipes

### Recipe 1: Back up a company file before month-end

Protect your data before posting a full period of transactions.

1. Open **File > Backup**.
2. Select the company from the drop-down and choose a destination folder outside the data directory.
3. Enter a backup name, tick **Verify backup after creation**, and click **OK**.
4. Confirm the `.ptb` file appears in the target folder.
​
**Gotcha:** A backup taken while another user is logged into the same company can be incomplete, so have everyone sign out first.

### Recipe 2: Enter and post a batch of customer invoices
​
Record sales invoices for the week and push them to the ledger.

1. Go to **Customers > Invoicing** and click **New Invoice**.
2. Pick the customer, set the invoice date, and add line items with product codes and quantities.
3. Save each invoice with **Save**, repeating for the batch.
4. Open **Customers > Invoicing > Post Invoices** and post the batch to the sales ledger.

**Gotcha:** Invoices left unposted do not affect the nominal ledger or aged debtors report until the post step runs.

### Recipe 3: Run a payroll period and produce payslips

Process a pay run and generate employee payslips.

1. Open **Payroll > Pay Runs** and click **New Pay Run**.
2. Select the pay frequency and period dates, then confirm the employees included.
3. Review calculated tax and deductions, adjusting any one-off payments.
4. Click **Process Pay Run**, then print or email payslips from the confirmation screen.

**Gotcha:** Changing an employee's tax code after the run is processed requires a correction run, not an edit to the closed period.

### Recipe 4: Reconcile the bank account

Match bank statement lines against recorded transactions.

1. Open **Bank > Reconcile** and select the bank account.
2. Enter the statement closing balance and date.
3. Tick off each cleared transaction, or use **Match** to pair statement lines automatically.
4. Save the reconciliation when the difference reaches zero.

**Gotcha:** Outstanding cheques from prior periods stay unmatched until they clear, so an early difference is normal.

### Recipe 5: Produce a balance sheet and income statement

Generate period-end financial reports for review.

1. Go to **Reports > Financials**.
2. Choose **Balance Sheet** and set the reporting date.
3. Click **Preview**, then use **Print** or **Export** to send a PDF.
4. Repeat with **Profit and Loss** for the same date range.

**Gotcha:** Reports read posted transactions only, so unposted batches will not appear in the figures.

### Recipe 6: Restore a backup to a test company

Recover data or rehearse a restore without touching live records.

1. Open **File > Restore**.
2. Browse to the `.ptb` backup file and select it.
3. Choose **Restore as new company** and enter a distinct company name.
4. Confirm the restored company opens and spot-check a recent invoice.

**Gotcha:** Restoring over an existing company permanently replaces its data, so always use a new company name for test restores.

## FAQ

### Can multiple users work in the same Sage 50 company at once?
Yes, when the company file sits on a shared network location and the Sage 50 Database Server is installed on the host machine. Each workstation needs its own licence and a mapped drive to the data folder.

### What file types does Sage 50 use for company data and backups?
Live company data is stored in a `.sai` folder containing several files, while backups are single `.ptb` files. Keep backups on a separate drive from the live data folder.
​
### How do I correct a transaction posted to a closed period?
Reopen the period under **Settings > Company Preferences > Periods**, or post a journal entry dated in the current open period to reverse the original. Audit trails retain both entries.

### Does Sage 50 handle VAT returns and Making Tax Digital?
Yes, Sage 50 supports VAT schemes and digital submission for Making Tax Digital where enabled for your region. Check that the correct VAT scheme is set in company preferences before running a return.

## Notes

Sage 50 is a commercial product of Sage Group plc. Product names, file formats, and menu paths referenced here belong to their respective owners and may change between releases.

<!-- m:3e87819236 -->

