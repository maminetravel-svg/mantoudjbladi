#!/usr/bin/env bash
# One-time hardening of a fresh Debian/Ubuntu VPS (plan 15.1). Run as root.
set -euo pipefail
DEPLOY_USER=${DEPLOY_USER:-deploy}

apt-get update
apt-get install -y ca-certificates curl ufw fail2ban unattended-upgrades
curl -fsSL https://get.docker.com | sh

id "$DEPLOY_USER" >/dev/null 2>&1 || adduser --disabled-password --gecos "" "$DEPLOY_USER"
usermod -aG docker "$DEPLOY_USER"
mkdir -p /home/$DEPLOY_USER/.ssh && cp ~/.ssh/authorized_keys /home/$DEPLOY_USER/.ssh/ && chown -R $DEPLOY_USER: /home/$DEPLOY_USER/.ssh

# SSH: keys only, no root login.
sed -i 's/^#\?PasswordAuthentication.*/PasswordAuthentication no/; s/^#\?PermitRootLogin.*/PermitRootLogin no/' /etc/ssh/sshd_config
systemctl restart ssh || systemctl restart sshd

ufw default deny incoming && ufw allow 22/tcp && ufw allow 80/tcp && ufw allow 443 && ufw --force enable
dpkg-reconfigure -f noninteractive unattended-upgrades
systemctl enable --now fail2ban

mkdir -p /srv/mfb/{site,tiles,secrets} && chown -R $DEPLOY_USER: /srv/mfb
echo "done: log in as $DEPLOY_USER and follow infra/README.md"
