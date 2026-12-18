import { CfnTable } from "aws-cdk-lib/aws-glue";
import type { CfnDatabase } from "aws-cdk-lib/aws-glue";
import type { IBucket } from "aws-cdk-lib/aws-s3";
import type { Construct } from "constructs";

interface Props {
  database: CfnDatabase;
  /** The table's name, which queries use. */
  name: string;
  bucket: IBucket;
  /** Where the table's files are in the bucket: `<prefix>/<yyyy>/<MM>/<dd>/`. */
  prefix: string;
  columns: CfnTable.ColumnProperty[];
}

/**
 * A table of the analytics database over Parquet files kept by day, with the
 * partition `day` as `yyyy/MM/dd`. Athena finds the days from the layout of the
 * keys, with no crawler; a query names the days it reads, such as `WHERE day >=
 * '2026/12/01'`.
 */
export default function createDailyParquetTable(
  scope: Construct,
  id: string,
  props: Props,
): CfnTable {
  const { account } = props.database.stack;
  const location = `s3://${props.bucket.bucketName}/${props.prefix}/`;
  return new CfnTable(scope, id, {
    catalogId: account,
    // Its name, through which the table waits for the database.
    databaseName: props.database.ref,
    tableInput: {
      name: props.name,
      tableType: "EXTERNAL_TABLE",
      partitionKeys: [{ name: "day", type: "string" }],
      parameters: {
        classification: "parquet",
        "projection.enabled": "true",
        "projection.day.type": "date",
        "projection.day.format": "yyyy/MM/dd",
        "projection.day.range": "2026/12/01,NOW",
        "projection.day.interval": "1",
        "projection.day.interval.unit": "DAYS",
        "storage.location.template": `${location}\${day}/`,
      },
      storageDescriptor: {
        columns: props.columns,
        location,
        inputFormat:
          "org.apache.hadoop.hive.ql.io.parquet.MapredParquetInputFormat",
        outputFormat:
          "org.apache.hadoop.hive.ql.io.parquet.MapredParquetOutputFormat",
        serdeInfo: {
          serializationLibrary:
            "org.apache.hadoop.hive.ql.io.parquet.serde.ParquetHiveSerDe",
        },
      },
    },
  });
}
