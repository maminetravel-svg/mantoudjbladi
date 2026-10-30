FROM postgres:17-alpine
RUN apk add --no-cache restic
COPY backup.sh scheduler.sh /usr/local/bin/
RUN chmod +x /usr/local/bin/backup.sh /usr/local/bin/scheduler.sh
CMD ["/usr/local/bin/scheduler.sh"]
