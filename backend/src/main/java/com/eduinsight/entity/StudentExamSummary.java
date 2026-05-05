package com.eduinsight.entity;

import com.baomidou.mybatisplus.annotation.IdType;
import com.baomidou.mybatisplus.annotation.TableId;
import com.baomidou.mybatisplus.annotation.TableName;
import lombok.Data;

import java.math.BigDecimal;
import java.time.LocalDateTime;

@Data
@TableName("student_exam_summary")
public class StudentExamSummary {
    @TableId(type = IdType.AUTO)
    private Long id;
    private Long studentId;
    private Long examId;
    private BigDecimal totalScore;
    private BigDecimal fullScore;
    private BigDecimal scoreRate;
    private Integer classRank;
    private String remark;
    private LocalDateTime createdAt;
    private LocalDateTime updatedAt;
}
