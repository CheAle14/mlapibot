pub struct StaffReplyApprove;

impl super::Migration for StaffReplyApprove {
    async fn apply(conn: &tokio_postgres::Transaction<'_>) -> crate::errors::DbResult<()> {
        conn.batch_execute(
            "
            ALTER TABLE staff_replies
            ADD COLUMN auto_approved BOOLEAN NOT NULL DEFAULT FALSE;
        ",
        )
        .await?;

        Ok(())
    }

    async fn undo(conn: &tokio_postgres::Transaction<'_>) -> crate::errors::DbResult<()> {
        conn.batch_execute("ALTER TABLE staff_replies DROP COLUMN auto_approved")
            .await?;

        Ok(())
    }
}
