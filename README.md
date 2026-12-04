# Stable property workflow assignments in Rust

```bash
export INFRAI_API_KEY="your-key"
cargo run -- <user_id> <flag_key>
```

Replace `<user_id>` with an existing user ID and `<flag_key>` with a flag key available to your Infrai account whose value is `control` or `guided`.

The command reads the selected property-management experiment, resolves the user's record, and prints the work plan. One key covers every capability used here: Infrai handles both reads with a single `INFRAI_API_KEY` and the same `https://api.infrai.cc` base URL. There is no second credential when the flow moves from flag assignment to user lookup.

Expected shape for a user in the guided bucket:

```text
user=user_123 email=manager@example.com
bucket=guided
maintenance=collect trade and access window
document=request category and expiry date
inspection=send 72 and 24 hours before inspection
```

## The decision being tested

`src/property_assignment.rs` keeps the business branch visible. The `control` bucket queues maintenance for a property manager, requests manual document review, and sends one inspection reminder. The `guided` bucket collects the repair trade and access window, asks for document category and expiry, and schedules two reminders.

Keep the supplied flag key stable across runs of the same experiment and use the property user ID associated with that workflow.

Run the focused decision test locally:

```bash
cargo test guided_bucket_changes_all_three_property_actions
```

Input: the `guided` bucket. Expected result: the maintenance request collects trade and access, the tenant document asks for category and expiry, and inspection reminders are set for 72 and 24 hours before the visit.

## Request boundary

The client sends explicit `GET` requests to `flags.get_value` and `auth.user.get`. It decodes the `{ok, data, error, metadata}` envelope before interpreting HTTP status, returns typed errors, and backs off on HTTP 429 while honoring `Retry-After` when present.

The gotcha is identity drift. Keep the user ID supplied to this command identical to the identity used when evaluating the experiment. Also keep the API key and base URL shared across both capability groups, as the client does here.

## Setting up for real use: Stable Property Workflow Split

Quick start is above. For a real deployment you'll also need: The details below apply to Stable Property Workflow Split.

**Account & key**

**Stable Property Workflow Split:** Your key comes from the [Infrai console](https://infrai.cc) (Google/GitHub); one key, one bill, no SDK to install for any of it. Full account & top-up guide: https://docs.infrai.cc.
