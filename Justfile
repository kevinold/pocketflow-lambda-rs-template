# PocketFlow Lambda Rust Template - Build and Deployment Automation
#
# USAGE:
#   just build-lambda [arch]     - Build Lambda artifact for specified architecture
#   just deploy-secrets [env]    - Deploy secrets to AWS Secrets Manager
#   just sam-build              - Build SAM artifact
#   just sam-deploy [env]       - Deploy SAM application
#   just deploy-dev             - Full deployment to dev environment
#   just deploy-prod            - Full deployment to prod environment

# --- Configuration Variables ---
# REPLACE: Update these values for your project
default_arch := "aarch64-unknown-linux-gnu"  # or "x86_64-unknown-linux-gnu"
crate_name := "your-project-name"            # REPLACE: Match Cargo.toml name
relative_lambda_zip_path := "target/lambda/" + crate_name + "/bootstrap.zip"
aws_region := "us-east-1"                    # REPLACE: Your AWS region

# Get AWS account ID using the configured region
get-aws-account:
    @aws sts get-caller-identity --region {{aws_region}} | jq -r '.Account'

# Example usage in another recipe (if needed)
show-aws-info:
    @echo "Region: {{aws_region}}"
    @echo "Account: $(just get-aws-account)"

# --- Build Lambda ---
# Builds Lambda artifact for AWS Lambda deployment
# Usage: just build-lambda [aarch64-unknown-linux-gnu|x86_64-unknown-linux-gnu]
build-lambda arch=default_arch:
    @echo "--- Building Lambda artifact (arch: {{arch}}) ---" >&2
    @export OPENSSL_DIR=/opt/homebrew/opt/openssl@3
    # Run build; recipe fails if command fails. Error output goes to stderr.
    @cargo lambda build --release --output-format zip --target {{arch}}
    # Assume path and make it absolute
    @echo "Build finished. Artifact at: $(realpath {{relative_lambda_zip_path}})" >&2
    # Output assumed absolute path to stdout
    @realpath {{relative_lambda_zip_path}}

# --- Deploy Secrets ---
# Deploys application secrets to AWS Secrets Manager
# Usage: just deploy-secrets [dev|staging|prod]
deploy-secrets environment="dev":
    @echo "--- Deploying Secrets to {{environment}} ---" >&2
    -@just _update-secret {{environment}}
    @just _create-secret-if-needed {{environment}}

_update-secret environment:
    #!/usr/bin/env bash
    aws_region="{{aws_region}}"
    env_vars_json=$(grep -v '^#' .env.local.{{environment}} | grep -v '^$' | jq -R 'split("=") | {(.[0]): .[1]}' | jq -s 'add')
    echo "Attempting to update secret {{crate_name}}/{{environment}}..."
    aws secretsmanager put-secret-value \
        --secret-id "{{crate_name}}/{{environment}}" \
        --secret-string "$env_vars_json" \
        --region "$aws_region"

_create-secret-if-needed environment:
    #!/usr/bin/env bash
    aws_region="{{aws_region}}"
    env_vars_json=$(grep -v '^#' .env.local.{{environment}} | grep -v '^$' | jq -R 'split("=") | {(.[0]): .[1]}' | jq -s 'add')
    if ! aws secretsmanager describe-secret --secret-id "{{crate_name}}/{{environment}}" --region "$aws_region" >/dev/null 2>&1; then
        echo "Update failed (secret doesn't exist). Creating {{crate_name}}/{{environment}}..."
        aws secretsmanager create-secret \
            --name "{{crate_name}}/{{environment}}" \
            --description "Application configuration for {{crate_name}} ({{environment}})" \
            --secret-string "$env_vars_json" \
            --region "$aws_region"
    else
        echo "Secret {{crate_name}}/{{environment}} already exists and was updated successfully."
    fi

# --- SAM Build ---
# Builds SAM application using AWS SAM CLI
sam-build:
    @echo "--- Building SAM artifact ---" >&2
    @sam build

# --- SAM Deploy ---
# Deploys SAM application to AWS
# Usage: just sam-deploy [dev|staging|prod]
sam-deploy environment="dev":
    @echo "--- Deploying SAM artifact to {{environment}} ---" >&2
    @sam deploy --config-env {{environment}} --parameter-overrides Environment={{environment}} AppConfigSecretName={{crate_name}}/{{environment}}

# --- Combined Build ---
# Builds both Lambda and SAM artifacts
build:
    @echo "--- Building all artifacts ---" >&2
    @just build-lambda
    @just sam-build

# --- Full Dev Deployment ---
# Complete deployment pipeline for dev environment
deploy-dev:
    @echo "--- Full Dev Deployment ---" >&2
    @just build-lambda
    @just sam-build
    @just deploy-secrets dev
    @just sam-deploy dev

# --- Full Prod Deployment ---
# Complete deployment pipeline for prod environment
deploy-prod:
    @echo "--- Full Prod Deployment ---" >&2
    @just build-lambda
    @just sam-build
    @just deploy-secrets prod
    @just sam-deploy prod

# --- Local Development ---
# Run locally with .env configuration
run-local:
    @echo "--- Running locally ---" >&2
    @cargo run

# Run tests
test:
    @echo "--- Running tests ---" >&2
    @cargo test

# Clean build artifacts
clean:
    @echo "--- Cleaning build artifacts ---" >&2
    @cargo clean
    @rm -rf .aws-sam
