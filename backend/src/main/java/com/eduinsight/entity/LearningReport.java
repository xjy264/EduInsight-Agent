package com.eduinsight.entity;

import com.baomidou.mybatisplus.annotation.IdType;
import com.baomidou.mybatisplus.annotation.TableId;
import com.baomidou.mybatisplus.annotation.TableName;
import lombok.Data;

import java.time.LocalDateTime;

@Data
@TableName("learning_report")
public class LearningReport {
    @TableId(type = IdType.AUTO)
    private Long id;
    private Long studentId;
    private Long examId;
    private String reportType;
    private String reportTitle;
    private String reportContent;
    private String reportDataJson;
    private LocalDateTime createdAt;
    private LocalDateTime updatedAt;
}
